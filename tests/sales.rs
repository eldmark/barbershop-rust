//! `sp_create_sale`, `trg_update_stock_after_sale`, `sp_generate_invoice` and the reservation completion of `createSale`.

mod common;

use app::models::{Reservation, ReservationStatus, Sale, SaleDetailProduct, SaleDetailService};
use app::services::Error;
use app::services::reservations::{self, NewReservation};
use app::services::sales::{self, Line, NewSale};
use laravel::testing::prelude::*;
use laravel::time::civil;

fn rule(error: &laravel::Error) -> &Error {
    error.downcast_ref::<Error>().expect("a business rule error")
}

struct Shop {
    client: u64,
    employee: u64,
}

async fn shop() -> Shop {
    Shop {
        client: common::user("client@x.com").await.id,
        employee: common::employee("emp@x.com").await.id,
    }
}

impl Shop {
    fn sale(&self, products: Vec<Line>, services: Vec<Line>) -> NewSale {
        NewSale {
            date: civil::date(2026, 6, 1),
            client_id: Some(self.client),
            employee_id: self.employee,
            reservation_id: None,
            products,
            services,
        }
    }

    async fn reservation(&self, service_id: u64) -> Reservation {
        reservations::book(NewReservation {
            date: civil::date(2026, 6, 1),
            time: civil::time(10, 0, 0, 0),
            client_id: self.client,
            employee_id: self.employee,
            service_id,
        })
        .await
        .unwrap()
    }
}

fn line(id: u64, quantity: i32) -> Line {
    Line { id, quantity }
}

async fn sale_count() -> u64 {
    laravel::db::table("sales").count().await.unwrap()
}

#[laravel::test]
async fn a_sale_takes_stock_off_and_totals_products_and_services_at_catalog_prices(_app: Application) {
    let shop = shop().await;
    let gel = common::product("Gel", "8.99", 5).await;
    let cut = common::service("Cut", "25.00", 30).await;

    let sale = sales::create(shop.sale(vec![line(gel.id, 2)], vec![line(cut.id, 1)]))
        .await
        .unwrap();

    assert_eq!(sale.total, common::money("42.98"));
    assert_eq!(common::stock_of(&gel).await, 3);
    let products = SaleDetailProduct::query()
        .filter(SaleDetailProduct::sale_id.eq(sale.id))
        .get()
        .await
        .unwrap();
    assert_eq!(
        (products.len(), products[0].quantity, products[0].unit_price.clone()),
        (1, 2, common::money("8.99"))
    );
    let services = SaleDetailService::query()
        .filter(SaleDetailService::sale_id.eq(sale.id))
        .get()
        .await
        .unwrap();
    assert_eq!(services.len(), 1);
}

#[laravel::test]
async fn a_sale_without_enough_stock_fails_and_writes_nothing(_app: Application) {
    let shop = shop().await;
    let gel = common::product("Gel", "8.99", 1).await;
    let before = sale_count().await;

    let error = sales::create(shop.sale(vec![line(gel.id, 2)], vec![]))
        .await
        .unwrap_err();

    assert!(matches!(rule(&error), Error::InsufficientStock { .. }));
    assert_eq!(common::stock_of(&gel).await, 1);
    assert_eq!(sale_count().await, before);
}

#[laravel::test]
async fn selling_exactly_the_stock_leaves_zero(_app: Application) {
    let shop = shop().await;
    let gel = common::product("Gel", "8.99", 2).await;

    sales::create(shop.sale(vec![line(gel.id, 2)], vec![])).await.unwrap();

    assert_eq!(common::stock_of(&gel).await, 0);
}

#[laravel::test]
async fn one_line_without_stock_rolls_back_the_lines_before_it(_app: Application) {
    let shop = shop().await;
    let ok = common::product("Gel", "8.99", 5).await;
    let short = common::product("Wax", "12.00", 0).await;
    let before = sale_count().await;

    let error = sales::create(shop.sale(vec![line(ok.id, 2), line(short.id, 1)], vec![]))
        .await
        .unwrap_err();

    assert!(matches!(rule(&error), Error::InsufficientStock { .. }));
    assert_eq!(common::stock_of(&ok).await, 5);
    assert_eq!(sale_count().await, before);
}

#[laravel::test]
async fn an_unknown_or_deleted_product_or_service_is_not_found(_app: Application) {
    let shop = shop().await;
    let gel = common::product("Gel", "8.99", 5).await;
    let id = gel.id;
    laravel::db::query!("UPDATE products SET deleted_at = NOW() WHERE id = {id}")
        .update()
        .await
        .unwrap();

    let error = sales::create(shop.sale(vec![line(id, 1)], vec![])).await.unwrap_err();
    assert!(matches!(rule(&error), Error::NotFound("product")));
    let error = sales::create(shop.sale(vec![], vec![line(999_999, 1)]))
        .await
        .unwrap_err();
    assert!(matches!(rule(&error), Error::NotFound("service")));
}

#[laravel::test]
async fn a_sale_needs_a_line_and_positive_quantities(_app: Application) {
    let shop = shop().await;
    let gel = common::product("Gel", "8.99", 5).await;

    let error = sales::create(shop.sale(vec![], vec![])).await.unwrap_err();
    assert!(matches!(rule(&error), Error::EmptySale));
    for quantity in [0, -1] {
        let error = sales::create(shop.sale(vec![line(gel.id, quantity)], vec![]))
            .await
            .unwrap_err();
        assert!(matches!(rule(&error), Error::InvalidQuantity));
    }
    assert_eq!(common::stock_of(&gel).await, 5);
}

#[laravel::test]
async fn a_sale_from_a_pending_reservation_completes_it(_app: Application) {
    let shop = shop().await;
    let cut = common::service("Cut", "25.00", 30).await;
    let reservation = shop.reservation(cut.id).await;
    let mut new = shop.sale(vec![], vec![line(cut.id, 1)]);
    new.reservation_id = Some(reservation.id);

    let sale = sales::create(new).await.unwrap();

    assert_eq!(sale.reservation_id, Some(reservation.id));
    let after = Reservation::query()
        .filter(Reservation::id.eq(reservation.id))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(after.status, ReservationStatus::Completed);
}

#[laravel::test]
async fn a_sale_cannot_use_a_reservation_that_is_already_final_and_writes_nothing(_app: Application) {
    let shop = shop().await;
    let gel = common::product("Gel", "8.99", 5).await;
    let cut = common::service("Cut", "25.00", 30).await;
    let reservation = shop.reservation(cut.id).await;
    reservations::cancel(reservation.id).await.unwrap();
    let mut new = shop.sale(vec![line(gel.id, 1)], vec![]);
    new.reservation_id = Some(reservation.id);
    let before = sale_count().await;

    let error = sales::create(new).await.unwrap_err();

    assert!(matches!(rule(&error), Error::InvalidTransition { .. }));
    assert_eq!(common::stock_of(&gel).await, 5);
    assert_eq!(sale_count().await, before);
}

#[laravel::test]
async fn generate_invoice_recomputes_the_total_from_the_lines(_app: Application) {
    let shop = shop().await;
    let gel = common::product("Gel", "8.99", 5).await;
    let cut = common::service("Cut", "25.00", 30).await;
    let sale = sales::create(shop.sale(vec![line(gel.id, 1)], vec![line(cut.id, 2)]))
        .await
        .unwrap();
    assert_eq!(sale.total, common::money("58.99"));

    let id = sale.id;
    laravel::db::query!("UPDATE sale_detail_services SET unit_price = 20.00 WHERE sale_id = {id}")
        .update()
        .await
        .unwrap();
    let total = sales::generate_invoice(id).await.unwrap();

    assert_eq!(total, common::money("48.99"));
    let stored = Sale::query().filter(Sale::id.eq(id)).first().await.unwrap().unwrap();
    assert_eq!(stored.total, total);
}

#[laravel::test]
async fn generate_invoice_of_an_unknown_sale_is_not_found(_app: Application) {
    let error = sales::generate_invoice(999_999).await.unwrap_err();

    assert!(matches!(rule(&error), Error::NotFound("sale")));
}

#[laravel::test]
async fn invoicing_a_reservation_sells_its_service_and_completes_it(_app: Application) {
    let shop = shop().await;
    let cut = common::service("Cut", "25.00", 30).await;
    let reservation = shop.reservation(cut.id).await;

    let sale = sales::invoice_reservation(reservation.id).await.unwrap();

    assert_eq!(sale.total, common::money("25.00"));
    assert_eq!(
        (sale.client_id, sale.employee_id, sale.reservation_id),
        (Some(shop.client), shop.employee, Some(reservation.id))
    );
    let lines = SaleDetailService::query()
        .filter(SaleDetailService::sale_id.eq(sale.id))
        .get()
        .await
        .unwrap();
    assert_eq!((lines.len(), lines[0].service_id, lines[0].quantity), (1, cut.id, 1));
    let after = Reservation::query()
        .filter(Reservation::id.eq(reservation.id))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(after.status, ReservationStatus::Completed);
}

#[laravel::test]
async fn a_reservation_is_invoiced_once_and_never_when_cancelled(_app: Application) {
    let shop = shop().await;
    let cut = common::service("Cut", "25.00", 30).await;
    let invoiced = shop.reservation(cut.id).await;
    sales::invoice_reservation(invoiced.id).await.unwrap();
    let cancelled = reservations::book(NewReservation {
        date: civil::date(2026, 6, 2),
        time: civil::time(10, 0, 0, 0),
        client_id: shop.client,
        employee_id: shop.employee,
        service_id: cut.id,
    })
    .await
    .unwrap();
    reservations::cancel(cancelled.id).await.unwrap();
    let before = sale_count().await;

    let error = sales::invoice_reservation(invoiced.id).await.unwrap_err();
    assert!(matches!(rule(&error), Error::AlreadyBilled));
    let error = sales::invoice_reservation(cancelled.id).await.unwrap_err();
    assert!(matches!(rule(&error), Error::InvalidTransition { .. }));
    let error = sales::invoice_reservation(999_999).await.unwrap_err();
    assert!(matches!(rule(&error), Error::NotFound("reservation")));
    assert_eq!(sale_count().await, before);
}

#[laravel::test]
async fn a_completed_reservation_without_a_sale_can_still_be_billed(_app: Application) {
    let shop = shop().await;
    let cut = common::service("Cut", "25.00", 30).await;
    let reservation = shop.reservation(cut.id).await;
    reservations::complete(reservation.id).await.unwrap();

    let sale = sales::invoice_reservation(reservation.id).await.unwrap();

    assert_eq!(sale.total, common::money("25.00"));
    assert_eq!(sale.reservation_id, Some(reservation.id));
    let after = Reservation::query()
        .filter(Reservation::id.eq(reservation.id))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(after.status, ReservationStatus::Completed);
}

#[laravel::test]
async fn a_completed_reservation_with_a_live_sale_is_not_billed_twice(_app: Application) {
    let shop = shop().await;
    let cut = common::service("Cut", "25.00", 30).await;
    let reservation = shop.reservation(cut.id).await;
    reservations::complete(reservation.id).await.unwrap();
    sales::invoice_reservation(reservation.id).await.unwrap();
    let before = sale_count().await;

    let error = sales::invoice_reservation(reservation.id).await.unwrap_err();

    assert!(matches!(rule(&error), Error::AlreadyBilled));
    assert_eq!(sale_count().await, before);
}

#[laravel::test]
async fn a_reservation_whose_sale_was_voided_can_be_billed_again(_app: Application) {
    let shop = shop().await;
    let cut = common::service("Cut", "25.00", 30).await;
    let reservation = shop.reservation(cut.id).await;
    let first = sales::invoice_reservation(reservation.id).await.unwrap();
    sales::void(first.id).await.unwrap();

    let second = sales::invoice_reservation(reservation.id).await.unwrap();

    assert_ne!(second.id, first.id);
    assert_eq!(second.total, common::money("25.00"));
    let error = sales::invoice_reservation(reservation.id).await.unwrap_err();
    assert!(matches!(rule(&error), Error::AlreadyBilled));
}

#[laravel::test]
async fn voiding_a_sale_soft_deletes_it_and_puts_the_stock_back(_app: Application) {
    let shop = shop().await;
    let gel = common::product("Gel", "10.00", 10).await;
    let cut = common::service("Cut", "25.00", 30).await;
    let sale = sales::create(shop.sale(vec![line(gel.id, 3)], vec![line(cut.id, 1)]))
        .await
        .unwrap();
    assert_eq!(common::stock_of(&gel).await, 7);

    sales::void(sale.id).await.unwrap();

    assert_eq!(common::stock_of(&gel).await, 10);
    let voided = Sale::query()
        .filter(Sale::id.eq(sale.id))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert!(voided.deleted_at.is_some());
    // The lines stay as the record of what was sold.
    assert_eq!(
        SaleDetailProduct::query()
            .filter(SaleDetailProduct::sale_id.eq(sale.id))
            .count()
            .await
            .unwrap(),
        1
    );
}

#[laravel::test]
async fn a_sale_cannot_be_voided_twice_or_when_unknown(_app: Application) {
    let shop = shop().await;
    let gel = common::product("Gel", "10.00", 10).await;
    let sale = sales::create(shop.sale(vec![line(gel.id, 3)], vec![])).await.unwrap();
    sales::void(sale.id).await.unwrap();

    for id in [sale.id, 999_999] {
        let error = sales::void(id).await.unwrap_err();
        assert!(matches!(rule(&error), Error::NotFound("sale")));
    }
    assert_eq!(common::stock_of(&gel).await, 10, "the stock came back once");
}

#[laravel::test]
async fn voiding_a_sale_of_a_deleted_product_still_returns_its_units(_app: Application) {
    let shop = shop().await;
    let gel = common::product("Gel", "10.00", 10).await;
    let sale = sales::create(shop.sale(vec![line(gel.id, 4)], vec![])).await.unwrap();
    let id = gel.id;
    laravel::db::query!("UPDATE products SET deleted_at = NOW(6) WHERE id = {id}")
        .update()
        .await
        .unwrap();

    sales::void(sale.id).await.unwrap();

    assert_eq!(common::stock_of(&gel).await, 10);
}

#[laravel::test]
async fn voiding_a_sale_with_the_same_product_twice_returns_both_lines(_app: Application) {
    let shop = shop().await;
    let gel = common::product("Gel", "10.00", 10).await;
    let sale = sales::create(shop.sale(vec![line(gel.id, 2), line(gel.id, 3)], vec![]))
        .await
        .unwrap();
    assert_eq!(common::stock_of(&gel).await, 5);

    sales::void(sale.id).await.unwrap();

    assert_eq!(common::stock_of(&gel).await, 10);
}

#[laravel::test]
async fn a_walk_in_sale_has_no_client(_app: Application) {
    let shop = shop().await;
    let cut = common::service("Cut", "25.00", 30).await;

    let sale = sales::create(NewSale {
        client_id: None,
        ..shop.sale(vec![], vec![line(cut.id, 1)])
    })
    .await
    .unwrap();

    assert_eq!(sale.client_id, None);
    assert_eq!(sale.total, common::money("25.00"));
}
