use laravel::db::Transaction;
use laravel::db::col;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.id();
            table.string("name").length(100).index();
            table.decimal("price", 10, 2);
            table.integer("stock");
            table.foreign_id("category_id").constrained().restrict_on_delete();
            table.foreign_id("supplier_id").constrained().restrict_on_delete();
            table.timestamps();
            table.soft_deletes();
            table.check("products_stock_check", col("stock").ge(0));
        })
        .await
}
