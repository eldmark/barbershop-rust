use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("reservations", |table| {
            table.id();
            table.date("date");
            table.time("time");
            table.enumeration("status", ["pending", "completed", "cancelled"]).default("pending");
            table.foreign_id("client_id").references("users").restrict_on_delete();
            table.foreign_id("employee_id").references("users").restrict_on_delete();
            table.foreign_id("service_id").constrained().restrict_on_delete();
            table.timestamps();
            table.soft_deletes();
            table.index(["employee_id", "date", "time"]);
            table.index(["client_id", "date"]);
        })
        .await
}
