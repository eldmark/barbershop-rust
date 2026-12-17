use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::view::View;
use serde_json::json;

use super::{ensure_slot, own, service};
use crate::models::User;
use crate::services::availability::{self, Hours};
use crate::services::reservations;

#[laravel::input]
#[validate(authenticated)]
pub struct Move {
    #[validate(required)]
    pub employee_id: u64,
    #[validate(required)]
    pub date: Date,
    #[validate(required)]
    pub time: String,
}

/// The booking page in reschedule mode: the service is fixed, only barber and time change.
pub async fn create(Authenticated(client): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<View> {
    let reservation = own(&client, id).await?;
    let service = service(reservation.service_id).await?;
    let hours = Hours::from_config();
    let (today, _) = availability::shop_now();
    let services = vec![super::home::service_row(&service)];

    Ok(view(
        "portal.booking",
        data! { services, hours => super::reservations::booking_window(&hours, today), reschedule => Some(id) },
    ))
}

/// Moves one of the client's own pending reservations to another barber, day or time.
pub async fn store(
    Authenticated(client): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(input): Valid<Move>,
) -> laravel::Result<Json<serde_json::Value>> {
    let reservation = own(&client, id).await?;
    availability::ensure_barber(input.employee_id).await?;
    let time = ensure_slot(&Hours::from_config(), input.date, &input.time)?;
    reservations::reschedule(reservation.id, input.date, time, input.employee_id).await?;

    Ok(Json(json!({ "redirect": "/mis-reservas" })))
}
