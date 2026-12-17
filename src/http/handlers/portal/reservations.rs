use laravel::db;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::view::View;
use serde_json::json;

use super::{ensure_slot, service};
use crate::models::User;
use crate::services::availability::{self, Hours};
use crate::services::reservations::{self, NewReservation};

#[laravel::input]
#[validate(authenticated)]
pub struct Booking {
    #[validate(required)]
    pub service_id: u64,
    #[validate(required)]
    pub employee_id: u64,
    #[validate(required)]
    pub date: Date,
    #[validate(required)]
    pub time: String,
}

/// The client's reservations, newest first. `editable` is whether the client may still cancel or move it.
pub async fn index(Authenticated(client): Authenticated<User>) -> laravel::Result<View> {
    let client_id = client.id;
    let (today, now) = availability::shop_now();
    let rows = db::query!(
        "SELECT reservations.id AS id,
                DATE_FORMAT(reservations.date, '%Y-%m-%d') AS date,
                TIME_FORMAT(reservations.time, '%H:%i') AS time,
                CAST(TIME_TO_SEC(reservations.time) DIV 60 AS SIGNED) AS minute,
                CAST(reservations.status AS CHAR) AS status,
                services.name AS service, CAST(services.price AS CHAR) AS price,
                CAST(services.duration_minutes AS SIGNED) AS minutes, users.name AS employee
         FROM reservations
         JOIN services ON services.id = reservations.service_id
         JOIN users ON users.id = reservations.employee_id
         WHERE reservations.client_id = {client_id} AND reservations.deleted_at IS NULL
         ORDER BY reservations.date DESC, reservations.time DESC, reservations.id DESC"
    )
    .select()
    .await?;
    let today = today.to_string();
    let reservations: Vec<_> = rows
        .iter()
        .map(|row| {
            let (date, status, minute): (String, String, i64) = (
                row.try_get("date").unwrap(),
                row.try_get("status").unwrap(),
                row.try_get("minute").unwrap(),
            );
            let upcoming = date > today || (date == today && minute >= i64::from(now));

            json!({
                "id": row.try_get::<u64>("id").unwrap(),
                "date": date,
                "time": row.try_get::<String>("time").unwrap(),
                "status": status,
                "service": row.try_get::<String>("service").unwrap(),
                "price": row.try_get::<String>("price").unwrap(),
                "minutes": row.try_get::<i64>("minutes").unwrap(),
                "employee": row.try_get::<String>("employee").unwrap(),
                "editable": status == "pending" && upcoming,
            })
        })
        .collect();

    Ok(view("portal.reservations", data! { reservations }))
}

/// The booking page: service, then barber and time, then confirm.
pub async fn create() -> laravel::Result<View> {
    let services = super::home::services().await?;
    let hours = Hours::from_config();
    let (today, _) = availability::shop_now();

    Ok(view(
        "portal.booking",
        data! { services, hours => booking_window(&hours, today), reschedule => None::<u64> },
    ))
}

/// Books for the logged-in client, whatever `client_id` the request carries.
pub async fn store(
    Authenticated(client): Authenticated<User>,
    Valid(input): Valid<Booking>,
) -> laravel::Result<(StatusCode, Json<serde_json::Value>)> {
    let service = service(input.service_id).await?;
    availability::ensure_barber(input.employee_id).await?;
    let time = ensure_slot(&Hours::from_config(), input.date, &input.time)?;
    reservations::book(NewReservation {
        date: input.date,
        time,
        client_id: client.id,
        employee_id: input.employee_id,
        service_id: service.id,
    })
    .await?;

    Ok((StatusCode::CREATED, Json(json!({ "redirect": "/mis-reservas" }))))
}

/// What the date picker needs: the first and last bookable days and the open weekdays.
pub fn booking_window(hours: &Hours, today: Date) -> serde_json::Value {
    json!({ "today": today.to_string(), "last": hours.last_day(today).to_string(), "days": hours.days() })
}
