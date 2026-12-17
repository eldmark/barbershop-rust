use laravel::prelude::*;
use serde_json::json;

use crate::services::sales;

#[laravel::input]
#[validate(authenticated)]
pub struct Invoice {
    #[validate(required)]
    pub reservation_id: u64,
}

/// `POST /operation/invoices`: bills a pending reservation (its service at the catalog price) and completes it.
pub async fn store(Valid(input): Valid<Invoice>) -> laravel::Result<Json<serde_json::Value>> {
    let sale = sales::invoice_reservation(input.reservation_id).await?;

    Ok(Json(json!({ "sale_id": sale.id, "total": sale.total })))
}
