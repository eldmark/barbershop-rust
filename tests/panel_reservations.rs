//! The reservations agenda and list, and invoicing a reservation, through HTTP and per role.

mod common;

use app::models::{Reservation, ReservationStatus, Sale};
use app::services::reservations::{self, NewReservation};
use laravel::testing::prelude::*;
use laravel::time::civil;
use serde_json::json;

const DAY: &str = "2026-06-01";

struct Shop {
    client: app::models::User,
    barber: app::models::User,
    cut: app::models::Service,
}

async fn shop() -> Shop {
    Shop {
        client: common::user("cliente@x.com").await,
        barber: common::employee("barbero@x.com").await,
        cut: common::service("Corte", "25.00", 30).await,
    }
}

impl Shop {
    fn body(&self, time: &str) -> serde_json::Value {
        json!({
            "date": DAY, "time": time,
            "client_id": self.client.id, "employee_id": self.barber.id, "service_id": self.cut.id
        })
    }

    async fn booked(&self, hour: u8) -> Reservation {
        reservations::book(NewReservation {
            date: civil::date(2026, 6, 1),
            time: civil::time(hour as i8, 0, 0, 0),
            client_id: self.client.id,
            employee_id: self.barber.id,
            service_id: self.cut.id,
        })
        .await
        .unwrap()
    }
}

async fn status_of(id: u64) -> ReservationStatus {
    Reservation::query()
        .filter(Reservation::id.eq(id))
        .first()
        .await
        .unwrap()
        .unwrap()
        .status
}

#[laravel::test]
async fn the_agenda_opens_for_staff_and_not_for_clients(app: Application) {
    let shop = shop().await;
    shop.booked(10).await;
    for (role, user) in common::staff().await {
        let response = app
            .get(format!("/operation/reservations?date={DAY}"))
            .acting_as(&user)
            .await;
        if role == "client" {
            response.assert_status(401);
        } else {
            response
                .assert_ok()
                .assert_see("reservations-agenda")
                .assert_see("cliente@x.com")
                .assert_see("barbero@x.com");
        }
    }
    app.get("/operation/reservations").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_agenda_defaults_to_today_and_ignores_a_bad_date(app: Application) {
    let admin = common::user_with_role("a@x.com", "admin").await;

    app.get("/operation/reservations").acting_as(&admin).await.assert_ok();
    app.get("/operation/reservations?date=not-a-date")
        .acting_as(&admin)
        .await
        .assert_ok();
}

#[laravel::test]
async fn only_staff_who_may_create_can_book(app: Application) {
    let shop = shop().await;
    let mut at = 9;
    for (role, user) in common::staff().await {
        at += 1;
        let response = app
            .post("/operation/reservations")
            .json(shop.body(&format!("{at}:00")))
            .acting_as(&user)
            .await;
        if ["admin", "employee"].contains(&role) {
            response.assert_ok().assert_json_path_where("id", |id: u64| id > 0);
        } else {
            response.assert_status(401);
        }
    }
}

#[laravel::test]
async fn booking_errors_are_answered_inline_with_their_status(app: Application) {
    let shop = shop().await;
    let employee = common::user_with_role("e@x.com", "employee").await;
    shop.booked(10).await;

    // The same barber at an overlapping time.
    app.post("/operation/reservations")
        .json(shop.body("10:15"))
        .acting_as(&employee)
        .await
        .assert_status(409);
    // A user without the employee role.
    let mut not_staff = shop.body("12:00");
    not_staff["employee_id"] = json!(shop.client.id);
    app.post("/operation/reservations")
        .json(not_staff)
        .acting_as(&employee)
        .await
        .assert_status(422);
    // An unknown service.
    let mut unknown = shop.body("12:00");
    unknown["service_id"] = json!(999_999);
    app.post("/operation/reservations")
        .json(unknown)
        .acting_as(&employee)
        .await
        .assert_status(404);
    // A time that is not a time.
    app.post("/operation/reservations")
        .json(shop.body("noon"))
        .acting_as(&employee)
        .await
        .assert_status(422);
    // Back to back is fine.
    app.post("/operation/reservations")
        .json(shop.body("10:30"))
        .acting_as(&employee)
        .await
        .assert_ok();
}

#[laravel::test]
async fn an_employee_reschedules_completes_and_cancels(app: Application) {
    let shop = shop().await;
    let employee = common::user_with_role("e@x.com", "employee").await;
    let moved = shop.booked(10).await;
    let done = shop.booked(12).await;
    let dropped = shop.booked(14).await;

    app.put(format!("/operation/reservations/{}", moved.id))
        .json(json!({"date": DAY, "time": "16:00", "employee_id": shop.barber.id}))
        .acting_as(&employee)
        .await
        .assert_ok();
    app.post(format!("/operation/reservations/{}/complete", done.id))
        .acting_as(&employee)
        .await
        .assert_ok();
    app.post(format!("/operation/reservations/{}/cancel", dropped.id))
        .acting_as(&employee)
        .await
        .assert_ok();

    assert_eq!(status_of(done.id).await, ReservationStatus::Completed);
    assert_eq!(status_of(dropped.id).await, ReservationStatus::Cancelled);
    let moved = Reservation::query()
        .filter(Reservation::id.eq(moved.id))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(moved.time, civil::time(16, 0, 0, 0));
    // A finished reservation stays finished.
    app.post(format!("/operation/reservations/{}/cancel", done.id))
        .acting_as(&employee)
        .await
        .assert_status(409);
    app.post("/operation/reservations/999999/complete")
        .acting_as(&employee)
        .await
        .assert_status(404);
}

#[laravel::test]
async fn cashier_and_manager_read_the_agenda_but_cannot_change_it(app: Application) {
    let shop = shop().await;
    let booked = shop.booked(10).await;
    for role in ["cashier", "manager"] {
        let user = common::user_with_role(&format!("{role}@x.com"), role).await;
        app.put(format!("/operation/reservations/{}", booked.id))
            .json(json!({"date": DAY, "time": "11:00", "employee_id": shop.barber.id}))
            .acting_as(&user)
            .await
            .assert_status(401);
        app.post(format!("/operation/reservations/{}/complete", booked.id))
            .acting_as(&user)
            .await
            .assert_status(401);
        app.post(format!("/operation/reservations/{}/cancel", booked.id))
            .acting_as(&user)
            .await
            .assert_status(401);
    }
    assert_eq!(status_of(booked.id).await, ReservationStatus::Pending);
}

#[laravel::test]
async fn the_list_view_shows_names_and_filters_by_status(app: Application) {
    let shop = shop().await;
    let admin = common::user_with_role("a@x.com", "admin").await;
    let pending = shop.booked(10).await;
    let cancelled = shop.booked(12).await;
    reservations::cancel(cancelled.id).await.unwrap();

    app.get("/operation/reservations/list")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("crud-index");
    let all = app
        .post("/operation/reservations/list/data")
        .json(json!({"draw": 1, "start": 0, "length": 50}))
        .acting_as(&admin)
        .await
        .text();
    assert!(all.contains("cliente@x.com") && all.contains("barbero@x.com") && all.contains("Corte"));

    let schema: serde_json::Value = app
        .get("/operation/reservations/list")
        .header("accept", "application/vnd.csgt.crud-index+json")
        .acting_as(&admin)
        .await
        .json();
    let status_column = schema["columns"]
        .as_array()
        .unwrap()
        .iter()
        .position(|column| column["label"] == "Estado")
        .expect("a status column");
    let only_pending: serde_json::Value = app
        .post("/operation/reservations/list/data")
        .json(json!({"draw": 1, "start": 0, "length": 500, "filters": [{"column": status_column, "value": "pending"}]}))
        .acting_as(&admin)
        .await
        .json();
    let ids: Vec<u64> = only_pending["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["DT_RowId"].as_u64().unwrap())
        .collect();
    assert!(
        ids.contains(&pending.id) && !ids.contains(&cancelled.id),
        "the demo data is there too"
    );
    assert_eq!(schema["createUrl"], json!(null), "nothing is created from the list");
    assert_eq!(schema["deleteUrl"], json!(null));
}

#[laravel::test]
async fn the_list_view_follows_the_read_permission(app: Application) {
    for (role, user) in common::staff().await {
        let response = app.get("/operation/reservations/list").acting_as(&user).await;
        if role == "client" {
            response.assert_status(401);
        } else {
            response.assert_ok();
        }
    }
}

#[laravel::test]
async fn invoicing_a_reservation_is_for_cashier_manager_and_admin(app: Application) {
    let shop = shop().await;
    for role in ["employee", "client"] {
        let user = common::user_with_role(&format!("{role}@x.com"), role).await;
        let booked = shop.booked(10).await;
        app.post("/operation/invoices")
            .json(json!({"reservation_id": booked.id}))
            .acting_as(&user)
            .await
            .assert_status(401);
        assert_eq!(status_of(booked.id).await, ReservationStatus::Pending);
        reservations::cancel(booked.id).await.unwrap();
    }

    let cashier = common::user_with_role("cashier@x.com", "cashier").await;
    let booked = shop.booked(10).await;
    let invoiced: serde_json::Value = app
        .post("/operation/invoices")
        .json(json!({"reservation_id": booked.id}))
        .acting_as(&cashier)
        .await
        .assert_ok()
        .json();
    let sale_id = invoiced["sale_id"].as_u64().unwrap();

    let sale = Sale::query()
        .filter(Sale::id.eq(sale_id))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(sale.total.to_string(), "25.00");
    assert_eq!(status_of(booked.id).await, ReservationStatus::Completed);
    // Billed once.
    app.post("/operation/invoices")
        .json(json!({"reservation_id": booked.id}))
        .acting_as(&cashier)
        .await
        .assert_status(409);
}

async fn billable_in_agenda(id: u64) -> bool {
    let blocks = app::services::panel::agenda(civil::date(2026, 6, 1)).await.unwrap();
    blocks.iter().find(|block| block.id == id).unwrap().billable
}

#[laravel::test]
async fn a_completed_unbilled_reservation_is_billed_over_http_once(app: Application) {
    let shop = shop().await;
    let cashier = common::user_with_role("cashier@x.com", "cashier").await;
    let employee = common::user_with_role("employee@x.com", "employee").await;
    let booked = shop.booked(10).await;
    reservations::complete(booked.id).await.unwrap();

    assert!(billable_in_agenda(booked.id).await);

    app.post("/operation/invoices")
        .json(json!({"reservation_id": booked.id}))
        .acting_as(&employee)
        .await
        .assert_status(401);

    let invoiced: serde_json::Value = app
        .post("/operation/invoices")
        .json(json!({"reservation_id": booked.id}))
        .acting_as(&cashier)
        .await
        .assert_ok()
        .json();
    let sale = Sale::query()
        .filter(Sale::id.eq(invoiced["sale_id"].as_u64().unwrap()))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(sale.total.to_string(), "25.00");
    assert_eq!(status_of(booked.id).await, ReservationStatus::Completed);

    app.post("/operation/invoices")
        .json(json!({"reservation_id": booked.id}))
        .acting_as(&cashier)
        .await
        .assert_status(409);
    assert!(!billable_in_agenda(booked.id).await);
}
