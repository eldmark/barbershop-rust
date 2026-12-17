use laravel::db::Transaction;

/// Each product has its own low-stock threshold; the dashboard and the products list compare `stock` with it.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE products ADD COLUMN min_stock INT NOT NULL DEFAULT 5 AFTER stock")
        .statement()
        .await?;
    tx.query("ALTER TABLE products ADD CONSTRAINT products_min_stock_check CHECK (min_stock >= 0)")
        .statement()
        .await?;

    Ok(())
}
