//! The dashboard: who sees it and the numbers it shows.

mod common;

use app::services::panel;
use app::services::reservations::{self, NewReservation};
use app::services::sales::{self, Line, NewSale};
use laravel::testing::prelude::*;
use laravel::time::civil;

#[laravel::test]
async fn the_dashboard_is_for_admin_and_manager(app: Application) {
    for (role, user) in common::staff().await {
        let response = app.get("/reports/dashboard").acting_as(&user).await;
        if ["admin", "manager"].contains(&role) {
            response.assert_ok().assert_see("dashboard-panel");
        } else {
            response.assert_status(401);
        }
    }
}

#[laravel::test]
async fn the_numbers_come_from_the_sales_reservations_and_stock_of_the_day(_app: Application) {
    // A day with no demo data.
    let today = civil::date(2031, 3, 10);
    let client = common::user("c@x.com").await;
    let barber = common::employee("b@x.com").await;
    let gel = common::product("Gel", "10.00", 12).await;
    let wax = common::product("Cera", "8.00", 3).await;
    let cut = common::service("Corte", "25.00", 30).await;
    let sell = |date, products: Vec<Line>, services: Vec<Line>| {
        sales::create(NewSale {
            date,
            client_id: Some(client.id),
            employee_id: barber.id,
            reservation_id: None,
            products,
            services,
        })
    };
    sell(
        today,
        vec![Line {
            id: gel.id,
            quantity: 4,
        }],
        vec![Line {
            id: cut.id,
            quantity: 2,
        }],
    )
    .await
    .unwrap(); // 40 + 50
    sell(
        today,
        vec![Line {
            id: wax.id,
            quantity: 1,
        }],
        vec![],
    )
    .await
    .unwrap(); // 8
    sell(
        civil::date(2031, 3, 8),
        vec![],
        vec![Line {
            id: cut.id,
            quantity: 1,
        }],
    )
    .await
    .unwrap(); // 25, two days ago
    let voided = sell(
        today,
        vec![Line {
            id: gel.id,
            quantity: 1,
        }],
        vec![],
    )
    .await
    .unwrap();
    sales::void(voided.id).await.unwrap();
    let book = |hour: i8| {
        reservations::book(NewReservation {
            date: today,
            time: civil::time(hour, 0, 0, 0),
            client_id: client.id,
            employee_id: barber.id,
            service_id: cut.id,
        })
    };
    let first = book(9).await.unwrap();
    book(11).await.unwrap();
    let cancelled = book(13).await.unwrap();
    reservations::cancel(cancelled.id).await.unwrap();
    reservations::complete(first.id).await.unwrap();

    let board = panel::dashboard(today).await.unwrap();

    assert_eq!(board.revenue_today.to_string(), "98.00", "voided sales do not count");
    assert_eq!(board.sales_today, 2);
    assert_eq!(board.reservations_today, 2, "cancelled ones are not on today's agenda");
    assert_eq!(board.pending_today, 1);
    assert!(
        board
            .low_stock
            .iter()
            .any(|product| product.name == "Cera" && product.stock == 2)
    );
    assert!(!board.low_stock.iter().any(|product| product.name == "Gel"));
    assert!(board.low_stock_count >= 1);
    assert_eq!(board.top_products[0].name, "Gel");
    assert_eq!(board.top_products[0].units, 4, "a voided line is not counted");
    assert_eq!(board.top_services[0].name, "Corte");
    assert_eq!(board.top_services[0].units, 3);
    assert_eq!(board.revenue_days.len(), 14);
    assert_eq!(board.revenue_days.last().unwrap().date, "2031-03-10");
    assert_eq!(board.revenue_days.last().unwrap().total.to_string(), "98.00");
    assert_eq!(board.revenue_days[11].total.to_string(), "25.00");
    assert_eq!(board.revenue_days[0].total.to_string(), "0.00");
}

#[laravel::test]
async fn the_page_hands_the_numbers_to_vue_as_json(app: Application) {
    let manager = common::user_with_role("m@x.com", "manager").await;

    let page = app
        .get("/reports/dashboard")
        .acting_as(&manager)
        .await
        .assert_ok()
        .text();

    for key in [
        "revenue_today",
        "reservations_today",
        "low_stock",
        "top_products",
        "top_services",
        "revenue_days",
    ] {
        assert!(page.contains(key), "{key} is in the props");
    }
}

#[laravel::test]
async fn low_stock_follows_each_products_own_minimum(_app: Application) {
    let today = civil::date(2031, 3, 10);
    let busy = common::product("Shampoo", "9.00", 10).await;
    let rare = common::product("Aceite", "9.00", 3).await;
    laravel::db::query!("UPDATE products SET min_stock = 20 WHERE id = {busy.id}")
        .statement()
        .await
        .unwrap();
    laravel::db::query!("UPDATE products SET min_stock = 2 WHERE id = {rare.id}")
        .statement()
        .await
        .unwrap();

    let board = panel::dashboard(today).await.unwrap();

    assert!(board.low_stock.iter().any(|p| p.name == "Shampoo" && p.min_stock == 20));
    assert!(
        !board.low_stock.iter().any(|p| p.name == "Aceite"),
        "3 units is fine for a minimum of 2"
    );
}
