use laravel::db::Transaction;

/// A walk-in sale has no registered client ("Consumidor final"). The foreign key stays.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE sales MODIFY client_id BIGINT UNSIGNED NULL")
        .statement()
        .await?;

    Ok(())
}
