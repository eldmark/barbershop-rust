//! The main flows end to end, through HTTP and as the people who live them: the client books, the staff serves and
//! bills, the admin voids.

mod common;

use app::models::{Reservation, ReservationStatus, Sale, User};
use laravel::testing::prelude::*;
use laravel::time::civil::Date;
use serde_json::{Value, json};

/// The first Wednesday at least `days` ahead: the shop is open and it is inside the booking window.
fn a_wednesday() -> Date {
    let mut date = laravel::time::today();
    for _ in 0..3 {
        date = date.tomorrow().unwrap();
    }
    while date.weekday().to_monday_one_offset() != 3 {
        date = date.tomorrow().unwrap();
    }
    date
}

async fn user_by_email(email: &str) -> User {
    User::query()
        .filter(User::email.eq(email))
        .first()
        .await
        .unwrap()
        .unwrap()
}

async fn reservation_of(client: &User) -> Reservation {
    Reservation::query()
        .filter(Reservation::client_id.eq(client.id))
        .first()
        .await
        .unwrap()
        .expect("the client has a reservation")
}

#[laravel::test]
async fn a_client_registers_books_and_sees_the_reservation(app: Application) {
    let barber = common::employee("barbero@x.com").await;
    let cut = common::service("Corte de flujo", "25.00", 30).await;

    let registered = app
        .post("/register")
        .form([
            ("name", "Cliente Nuevo"),
            ("email", "nuevo@x.com"),
            ("password", "una-clave-larga-0123"),
            ("password_confirmation", "una-clave-larga-0123"),
        ])
        .await;
    registered.assert_redirect_to("/inicio");
    let client = user_by_email("nuevo@x.com").await;

    app.post("/reservar")
        .with_cookies_from(&registered)
        .json(json!({
            "service_id": cut.id, "employee_id": barber.id,
            "date": a_wednesday().to_string(), "time": "10:30"
        }))
        .await
        .assert_created();

    let mine = reservation_of(&client).await;
    assert_eq!(
        (mine.status, mine.service_id, mine.employee_id),
        (ReservationStatus::Pending, cut.id, barber.id)
    );
    app.get("/mis-reservas")
        .with_cookies_from(&registered)
        .await
        .assert_ok()
        .assert_see("Corte de flujo");
}

#[laravel::test]
async fn an_employee_completes_one_reservation_and_the_cashier_bills_another(app: Application) {
    let barber = common::employee("barbero@x.com").await;
    let cashier = common::user_with_role("caja@x.com", "cashier").await;
    let client = common::user_with_role("cliente@x.com", "client").await;
    let cut = common::service("Corte", "25.00", 30).await;
    let day = a_wednesday().to_string();
    for time in ["10:00", "11:00"] {
        app.post("/reservar")
            .acting_as(&client)
            .json(json!({"service_id": cut.id, "employee_id": barber.id, "date": day, "time": time}))
            .await
            .assert_created();
    }
    let reservations = Reservation::query()
        .filter(Reservation::client_id.eq(client.id))
        .order_by(Reservation::time)
        .get()
        .await
        .unwrap();
    let (first, second) = (&reservations[0], &reservations[1]);

    app.post(format!("/operation/reservations/{}/complete", first.id))
        .json(json!({}))
        .acting_as(&barber)
        .await
        .assert_ok();

    let billed: Value = app
        .post("/operation/invoices")
        .json(json!({"reservation_id": second.id}))
        .acting_as(&cashier)
        .await
        .assert_ok()
        .json();
    let sale_id = billed["sale_id"].as_u64().unwrap();
    app.get(format!("/operation/sales/{sale_id}"))
        .acting_as(&cashier)
        .await
        .assert_ok()
        .assert_see("Corte");

    let status = |id: u64| async move {
        Reservation::query()
            .filter(Reservation::id.eq(id))
            .first()
            .await
            .unwrap()
            .unwrap()
            .status
    };
    assert_eq!(status(first.id).await, ReservationStatus::Completed);
    assert_eq!(status(second.id).await, ReservationStatus::Completed);
    let sale = Sale::query()
        .filter(Sale::id.eq(sale_id))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        (sale.total.to_string().as_str(), sale.client_id),
        ("25.00", Some(client.id))
    );
}

#[laravel::test]
async fn the_admin_voids_a_sale_and_the_stock_returns(app: Application) {
    let admin = common::user_with_role("jefe@x.com", "admin").await;
    let barber = common::employee("barbero@x.com").await;
    let gel = common::product("Gel de flujo", "10.00", 8).await;

    let sold: Value = app
        .post("/operation/sales")
        .json(json!({"employee_id": barber.id, "products": [{"id": gel.id, "quantity": 3}]}))
        .acting_as(&admin)
        .await
        .assert_ok()
        .json();
    assert_eq!(common::stock_of(&gel).await, 5);

    app.delete(format!("/operation/sales/{}", sold["id"]))
        .json(json!({}))
        .acting_as(&admin)
        .await
        .assert_ok();

    assert_eq!(common::stock_of(&gel).await, 8);
}
