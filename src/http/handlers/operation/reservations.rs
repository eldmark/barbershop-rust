//! The agenda (one column per employee), its actions, and the filterable list. The agenda and its actions are
//! plain handlers; the list is a read-only csgt-crud screen.

use csgt_crud::{Crud, CrudPermissions, Direction, Field, Relation};
use laravel::prelude::*;
use laravel::routing::Params;
use laravel::time::civil::{Date, Time};
use laravel::view::View;
use serde_json::json;

use crate::http::handlers::crud;
use crate::models::Reservation;
use crate::services::panel;
use crate::services::reservations::{self, NewReservation};

#[laravel::query]
pub struct Day {
    date: Option<Date>,
}

/// `GET /operation/reservations?date=`: the agenda of a day (today by default).
pub async fn index(Query(day): Query<Day>, request: Request) -> laravel::Result<View> {
    let date = day.date.unwrap_or_else(laravel::time::today);
    let day = date.to_string();
    let employees = panel::people_with_role("employee").await?;
    let clients = panel::people_with_role("client").await?;
    let blocks = panel::agenda(date).await?;
    let services = panel::services().await?;
    let can_change = crud::can(&request, "operation.reservations.update").await?;
    let can_create = crud::can(&request, "operation.reservations.store").await?;
    let can_invoice = crud::can(&request, "operation.invoices.store").await?;

    Ok(view(
        "operation.agenda",
        data! {
            agenda => json!({
                "date": day,
                "previous": date.yesterday().map(|d| d.to_string()).unwrap_or_default(),
                "next": date.tomorrow().map(|d| d.to_string()).unwrap_or_default(),
                "employees": employees,
                "clients": clients,
                "services": services,
                "blocks": blocks,
                "can": { "create": can_create, "update": can_change, "invoice": can_invoice },
            }),
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Booking {
    pub date: Date,
    #[validate(required)]
    pub time: String,
    pub client_id: u64,
    pub employee_id: u64,
    pub service_id: u64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct Reschedule {
    pub date: Date,
    #[validate(required)]
    pub time: String,
    pub employee_id: u64,
}

/// Reads `9:00`, `09:00` or `09:00:00`.
fn clock(text: &str) -> laravel::Result<Time> {
    let mut parts = text.trim().split(':');
    let parse = |part: Option<&str>| part.map_or(Some(0), |part| part.parse::<i8>().ok());
    let (hour, minute, second) = (parse(parts.next()), parse(parts.next()), parse(parts.next()));
    match (hour, minute, second) {
        (Some(hour), Some(minute), Some(second)) if parts.next().is_none() => {
            Time::new(hour, minute, second, 0).map_err(|_| bad_time())
        }
        _ => Err(bad_time()),
    }
}

fn bad_time() -> laravel::Error {
    laravel::abort_with(422, "La hora no es válida.")
}

/// `POST /operation/reservations`: books a reservation.
pub async fn store(Valid(input): Valid<Booking>) -> laravel::Result<Json<serde_json::Value>> {
    let reservation = reservations::book(NewReservation {
        date: input.date,
        time: clock(&input.time)?,
        client_id: input.client_id,
        employee_id: input.employee_id,
        service_id: input.service_id,
    })
    .await?;

    Ok(Json(json!({ "id": reservation.id })))
}

/// `PUT /operation/reservations/{id}`: moves a pending reservation to another time or employee.
pub async fn update(
    Params(id): Params<u64>,
    Valid(input): Valid<Reschedule>,
) -> laravel::Result<Json<serde_json::Value>> {
    let reservation = reservations::reschedule(id, input.date, clock(&input.time)?, input.employee_id).await?;

    Ok(Json(json!({ "id": reservation.id })))
}

/// `POST /operation/reservations/{id}/complete`; it needs the `update` permission.
pub async fn complete(Params(id): Params<u64>) -> laravel::Result<Json<serde_json::Value>> {
    reservations::complete(id).await?;

    Ok(Json(json!({ "id": id, "status": "completed" })))
}

/// `POST /operation/reservations/{id}/cancel`; it needs the `update` permission.
pub async fn cancel(Params(id): Params<u64>) -> laravel::Result<Json<serde_json::Value>> {
    reservations::cancel(id).await?;

    Ok(Json(json!({ "id": id, "status": "cancelled" })))
}

/// The list view: every reservation with names, filterable by column, read-only.
fn list_screen() -> Crud<Reservation> {
    Crud::new()
        .title("Reservas")
        .module("operation.reservations")
        .permissions(CrudPermissions::NONE)
        .relation("client", Relation::belongs_to("users", "client_id", "id"))
        .relation("employee", Relation::belongs_to("users", "employee_id", "id"))
        .relation("service", Relation::belongs_to("services", "service_id", "id"))
        .field(Field::text("id").label("Id"))
        .field(Field::text("date").label("Fecha"))
        .field(Field::text("time").label("Hora"))
        .field(Field::text("client.name AS client_name").label("Cliente"))
        .field(Field::text("employee.name AS employee_name").label("Barbero"))
        .field(Field::text("service.name AS service_name").label("Servicio"))
        .field(
            Field::enumeration(
                "status",
                [
                    ("pending", "Pendiente"),
                    ("completed", "Completada"),
                    ("cancelled", "Cancelada"),
                ],
            )
            .label("Estado"),
        )
        .filter(Reservation::active())
        .order_by(1, Direction::Desc)
}

/// `GET /operation/reservations/list`.
pub async fn list(request: Request) -> laravel::Result<Response> {
    list_screen().index(&request).await
}

/// `POST /operation/reservations/list/data`.
pub async fn list_data(request: Request) -> laravel::Result<Response> {
    list_screen().data(&request).await
}
