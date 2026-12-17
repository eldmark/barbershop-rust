//! Sales: stock, totals and invoices (`sp_create_sale`, `trg_update_stock_after_sale`, `sp_generate_invoice`) and the
//! reservation completion that the original's `createSale` did.

use laravel::db;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::time::civil::Date;

use super::{Error, reservations};
use crate::models::{Product, Reservation, ReservationStatus, Sale, Service};

/// A product or service line: what and how many. The price is the catalog's, never the caller's.
pub struct Line {
    pub id: u64,
    pub quantity: i32,
}

pub struct NewSale {
    pub date: Date,
    /// `None` is a walk-in ("Consumidor final").
    pub client_id: Option<u64>,
    pub employee_id: u64,
    pub reservation_id: Option<u64>,
    pub products: Vec<Line>,
    pub services: Vec<Line>,
}

/// Records a sale: each product line takes its quantity off the stock, each line is priced from the catalog, the
/// total is the sum of the lines, and a reservation the sale pays for is completed. All of it or nothing.
///
/// # Errors
///
/// `EmptySale` without lines; `InvalidQuantity` for a quantity that is not positive; `NotFound` for an unknown
/// product, service or reservation; `InsufficientStock`; `InvalidTransition` when the reservation is not pending.
pub async fn create(sale: NewSale) -> laravel::Result<Sale> {
    record(sale, true).await
}

/// `create`, where `complete_reservation` says whether the sale moves its pending reservation to completed.
async fn record(sale: NewSale, complete_reservation: bool) -> laravel::Result<Sale> {
    if sale.products.is_empty() && sale.services.is_empty() {
        return Err(Error::EmptySale.into());
    }
    if sale
        .products
        .iter()
        .chain(&sale.services)
        .any(|line| line.quantity <= 0)
    {
        return Err(Error::InvalidQuantity.into());
    }

    db::transaction(async |_| {
        let created = create!(Sale {
            date: sale.date,
            client_id: sale.client_id,
            employee_id: sale.employee_id,
            reservation_id: sale.reservation_id,
        })
        .await?;
        let sale_id = created.id;

        for Line { id, quantity } in &sale.products {
            let product = Product::query()
                .filter(Product::id.eq(*id) & Product::active())
                .first()
                .await?
                .ok_or(Error::NotFound("product"))?;
            // One conditional UPDATE is the check and the decrement: two sales cannot both take the last unit.
            let taken = db::query!(
                "UPDATE products SET stock = stock - {quantity}, updated_at = NOW(6) WHERE id = {id} AND stock >= {quantity}"
            )
            .update()
            .await?;
            if taken == 0 {
                return Err(Error::InsufficientStock { product: product.name }.into());
            }
            let price = product.price;
            db::query!(
                "INSERT INTO sale_detail_products (sale_id, product_id, quantity, unit_price, created_at, updated_at)
                 VALUES ({sale_id}, {id}, {quantity}, {price}, NOW(6), NOW(6))"
            )
            .insert()
            .await?;
        }

        for Line { id, quantity } in &sale.services {
            let service = Service::query()
                .filter(Service::id.eq(*id) & Service::active())
                .first()
                .await?
                .ok_or(Error::NotFound("service"))?;
            let price = service.price;
            db::query!(
                "INSERT INTO sale_detail_services (sale_id, service_id, quantity, unit_price, created_at, updated_at)
                 VALUES ({sale_id}, {id}, {quantity}, {price}, NOW(6), NOW(6))"
            )
            .insert()
            .await?;
        }

        if let Some(reservation_id) = sale.reservation_id.filter(|_| complete_reservation) {
            reservations::complete(reservation_id).await?;
        }
        generate_invoice(sale_id).await?;

        Ok(Sale::query().filter(Sale::id.eq(sale_id)).first().await?.expect("the sale was just created"))
    })
    .await
}

/// Stores a sale's total as the sum of its product and service lines, and returns it.
///
/// # Errors
///
/// `NotFound` for an unknown or deleted sale.
pub async fn generate_invoice(sale_id: u64) -> laravel::Result<Decimal> {
    db::transaction(async |_| {
        Sale::query()
            .filter(Sale::id.eq(sale_id) & Sale::active())
            .lock_for_update()
            .first()
            .await?
            .ok_or(Error::NotFound("sale"))?;

        db::query!(
            "UPDATE sales SET updated_at = NOW(6), total =
                COALESCE((SELECT SUM(quantity * unit_price) FROM sale_detail_products WHERE sale_id = {sale_id}), 0) +
                COALESCE((SELECT SUM(quantity * unit_price) FROM sale_detail_services WHERE sale_id = {sale_id}), 0)
             WHERE id = {sale_id}"
        )
        .update()
        .await?;

        let total = db::query!("SELECT total FROM sales WHERE id = {sale_id}")
            .scalar::<Decimal>()
            .await?;

        Ok(total.expect("the sale exists"))
    })
    .await
}

/// Bills a reservation: a sale with its service at today's catalog price, for its client and employee. A pending
/// reservation is completed by it; a completed one (closed without being billed) stays completed. Deliberate
/// difference from the original, which billed pending reservations only.
///
/// The reservation row is locked, so two bills of it take turns and the second sees the first one's sale.
///
/// # Errors
///
/// `NotFound` for an unknown or deleted reservation; `InvalidTransition` when it is cancelled; `AlreadyBilled`
/// when it is completed and has a sale that was not voided.
pub async fn invoice_reservation(reservation_id: u64) -> laravel::Result<Sale> {
    db::transaction(async |_| {
        let reservation = Reservation::query()
            .filter(Reservation::id.eq(reservation_id) & Reservation::active())
            .lock_for_update()
            .first()
            .await?
            .ok_or(Error::NotFound("reservation"))?;
        match reservation.status {
            ReservationStatus::Pending => {}
            ReservationStatus::Completed => {
                let sale = Sale::query()
                    .filter(Sale::reservation_id.eq(reservation_id) & Sale::active())
                    .first()
                    .await?;
                if sale.is_some() {
                    return Err(Error::AlreadyBilled.into());
                }
            }
            ReservationStatus::Cancelled => {
                return Err(Error::InvalidTransition {
                    from: reservation.status,
                    to: ReservationStatus::Completed,
                }
                .into());
            }
        }
        let completes = reservation.status == ReservationStatus::Pending;

        record(
            NewSale {
                date: laravel::time::today(),
                client_id: Some(reservation.client_id),
                employee_id: reservation.employee_id,
                reservation_id: Some(reservation_id),
                products: vec![],
                services: vec![Line {
                    id: reservation.service_id,
                    quantity: 1,
                }],
            },
            completes,
        )
        .await
    })
    .await
}

/// Voids a sale: soft-deletes it and puts every product line's quantity back on the stock, even when the product
/// has since been deleted. The lines stay as the record. The original's `deleteSale` removed the rows and kept
/// the stock taken off.
///
/// # Errors
///
/// `NotFound` for an unknown or already voided sale.
pub async fn void(sale_id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        Sale::query()
            .filter(Sale::id.eq(sale_id) & Sale::active())
            .lock_for_update()
            .first()
            .await?
            .ok_or(Error::NotFound("sale"))?;

        db::query!(
            "UPDATE products SET updated_at = NOW(6), stock = stock +
                (SELECT SUM(quantity) FROM sale_detail_products WHERE sale_id = {sale_id} AND product_id = products.id)
             WHERE id IN (SELECT product_id FROM sale_detail_products WHERE sale_id = {sale_id})"
        )
        .update()
        .await?;
        db::query!("UPDATE sales SET deleted_at = NOW(6), updated_at = NOW(6) WHERE id = {sale_id}")
            .update()
            .await?;

        Ok(())
    })
    .await
}
