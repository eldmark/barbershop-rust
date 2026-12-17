use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("suppliers", |table| {
            table.id();
            table.string("name").length(100);
            table.string("contact").length(100).nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
