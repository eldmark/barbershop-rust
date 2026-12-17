use laravel::db;
use laravel::prelude::*;
use laravel::view::View;
use serde_json::json;

use crate::models::Service;

/// The services board as rows: `price` stays a string so no cent is lost on the way to the page.
pub async fn services() -> laravel::Result<Vec<serde_json::Value>> {
    let rows = db::query!(
        "SELECT id, name, CAST(price AS CHAR) AS price, CAST(duration_minutes AS SIGNED) AS minutes
         FROM services WHERE deleted_at IS NULL ORDER BY id"
    )
    .select()
    .await?;

    Ok(rows
        .iter()
        .map(|row| {
            json!({
                "id": row.try_get::<u64>("id").unwrap(),
                "name": row.try_get::<String>("name").unwrap(),
                "price": row.try_get::<String>("price").unwrap(),
                "minutes": row.try_get::<i64>("minutes").unwrap(),
            })
        })
        .collect())
}

pub fn service_row(service: &Service) -> serde_json::Value {
    json!({
        "id": service.id,
        "name": service.name,
        "price": service.price.to_string(),
        "minutes": service.duration_minutes,
    })
}

/// The public landing page: the statement, one call to action and the services board.
pub async fn show() -> laravel::Result<View> {
    let services = services().await?;

    Ok(view("portal.home", data! { services }))
}
