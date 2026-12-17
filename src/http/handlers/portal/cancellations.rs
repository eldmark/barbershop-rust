use laravel::prelude::*;
use serde_json::json;

use super::own;
use crate::models::User;
use crate::services::reservations;

/// Cancels one of the client's own pending reservations (404 for anyone else's, 409 when it is not pending).
pub async fn store(
    Authenticated(client): Authenticated<User>,
    Params(id): Params<u64>,
) -> laravel::Result<Json<serde_json::Value>> {
    let reservation = own(&client, id).await?;
    reservations::cancel(reservation.id).await?;

    Ok(Json(json!({ "redirect": "/mis-reservas" })))
}
