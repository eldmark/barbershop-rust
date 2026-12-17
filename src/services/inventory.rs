//! Stock the shop buys (`sp_restock_product`).

use laravel::db;

use super::Error;

/// Adds `quantity` units to a product's stock and returns the new stock.
///
/// # Errors
///
/// `InvalidQuantity` unless `quantity` is positive; `NotFound` when the product does not exist or was deleted.
pub async fn restock(product_id: u64, quantity: i32) -> laravel::Result<i32> {
    if quantity <= 0 {
        return Err(Error::InvalidQuantity.into());
    }

    db::transaction(async |_| {
        let updated = db::query!(
            "UPDATE products SET stock = stock + {quantity}, updated_at = NOW(6)
             WHERE id = {product_id} AND deleted_at IS NULL"
        )
        .update()
        .await?;
        if updated == 0 {
            return Err(Error::NotFound("product").into());
        }

        let stock = db::query!("SELECT stock FROM products WHERE id = {product_id}")
            .scalar::<i32>()
            .await?;

        Ok(stock.expect("the product was just updated"))
    })
    .await
}
