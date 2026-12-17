use laravel::db::Transaction;

/// The product form has no stock field: a new product starts empty and a restock fills it.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE products ALTER COLUMN stock SET DEFAULT 0")
        .statement()
        .await?;

    Ok(())
}
