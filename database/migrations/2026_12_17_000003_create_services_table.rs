use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("services", |table| {
            table.id();
            table.string("name").length(100);
            table.decimal("price", 10, 2);
            // New in the rewrite: reservations need a length to detect overlaps and the portal shows it.
            table.small_integer("duration_minutes").unsigned().default(30);
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
