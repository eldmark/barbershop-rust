//! `sp_restock_product`.

mod common;

use app::services::{Error, inventory};
use laravel::testing::prelude::*;

#[laravel::test]
async fn restock_adds_to_the_stock_and_returns_the_new_stock(_app: Application) {
    let product = common::product("Pomade", "10.00", 5).await;

    assert_eq!(inventory::restock(product.id, 7).await.unwrap(), 12);
    assert_eq!(common::stock_of(&product).await, 12);
}

#[laravel::test]
async fn restock_rejects_a_quantity_that_is_not_positive(_app: Application) {
    let product = common::product("Pomade", "10.00", 5).await;

    for quantity in [0, -3] {
        let error = inventory::restock(product.id, quantity).await.unwrap_err();
        assert!(matches!(error.downcast_ref::<Error>(), Some(Error::InvalidQuantity)));
    }
    assert_eq!(common::stock_of(&product).await, 5);
}

#[laravel::test]
async fn restock_of_an_unknown_or_deleted_product_is_not_found(_app: Application) {
    let product = common::product("Pomade", "10.00", 5).await;
    let id = product.id;
    laravel::db::query!("UPDATE products SET deleted_at = NOW() WHERE id = {id}")
        .update()
        .await
        .unwrap();

    for id in [id, id + 9999] {
        let error = inventory::restock(id, 1).await.unwrap_err();
        assert!(matches!(
            error.downcast_ref::<Error>(),
            Some(Error::NotFound("product"))
        ));
    }
}
