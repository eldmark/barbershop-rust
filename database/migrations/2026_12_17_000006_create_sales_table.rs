use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("sales", |table| {
            table.id();
            table.date("date").index();
            table.decimal("total", 10, 2).default(0);
            table.foreign_id("client_id").references("users").restrict_on_delete();
            table.foreign_id("employee_id").references("users").restrict_on_delete();
            table.foreign_id("reservation_id").nullable().references("reservations").restrict_on_delete();
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
