use laravel::prelude::*;
use laravel::routing::Params;
use laravel::view::View;
use serde_json::json;

use crate::models::Product;
use crate::services::inventory;

#[laravel::input]
#[validate(authenticated)]
pub struct Restock {
    #[validate(required, min_value(1))]
    pub quantity: i32,
}

/// `GET /inventory/products/{id}/restock`: the restock form of one product.
pub async fn create(Params(id): Params<u64>) -> laravel::Result<View> {
    let product = Product::query()
        .filter(Product::id.eq(id) & Product::active())
        .first()
        .await?
        .ok_or_else(|| laravel::abort_with(404, "There is no such product."))?;

    Ok(view(
        "inventory.restock",
        data! { product => json!({ "id": product.id, "name": product.name, "stock": product.stock }) },
    ))
}

/// `POST /inventory/products/{id}/restock`: adds units and answers the new stock.
pub async fn store(Params(id): Params<u64>, Valid(input): Valid<Restock>) -> laravel::Result<Json<serde_json::Value>> {
    let stock = inventory::restock(id, input.quantity).await?;

    Ok(Json(json!({ "stock": stock })))
}
