use laravel::prelude::*;
use serde_json::json;

use super::{own, service};
use crate::models::User;
use crate::services::availability::{self, Hours};

#[laravel::query]
pub struct Day {
    service: u64,
    date: laravel::time::civil::Date,
    /// The reservation being moved: its own minutes count as free.
    reschedule: Option<u64>,
}

/// The slot grid of a day: every barber with the starts where `service` still fits.
pub async fn index(
    Authenticated(client): Authenticated<User>,
    Query(day): Query<Day>,
) -> laravel::Result<Json<serde_json::Value>> {
    let service = service(day.service).await?;
    if let Some(id) = day.reschedule {
        own(&client, id).await?;
    }
    let hours = Hours::from_config();
    let employees = availability::grid(&hours, &service, day.date, day.reschedule).await?;

    let open = hours.bookable(day.date, availability::shop_now().0);

    Ok(Json(json!({ "open": open, "employees": employees })))
}
