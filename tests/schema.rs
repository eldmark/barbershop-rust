//! The domain schema and the demo data adapted from the original `db/init.sql`.

use app::models::{Category, Product, Reservation, Sale, Service, Supplier};
use app::testing::DEMO_PASSWORD;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

const SOFT_DELETED: &[&str] = &[
    "categories",
    "suppliers",
    "services",
    "products",
    "reservations",
    "sales",
];
const TABLES: &[&str] = &[
    "categories",
    "suppliers",
    "services",
    "products",
    "reservations",
    "sales",
    "sale_detail_products",
    "sale_detail_services",
];

async fn count(table: &str) -> laravel::Result<u64> {
    laravel::db::table(table).count().await
}

#[laravel::test]
async fn the_domain_tables_exist_and_the_main_ones_soft_delete(_app: Application) -> laravel::Result<()> {
    for &table in TABLES {
        let columns = laravel::db::query!(
            "SELECT COLUMN_NAME FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = {table}"
        )
        .select()
        .await?;
        let names: Vec<String> = columns.iter().map(|c| c.try_get("COLUMN_NAME").unwrap()).collect();
        assert!(!names.is_empty(), "{table} exists");
        assert_eq!(
            names.contains(&"deleted_at".to_owned()),
            SOFT_DELETED.contains(&table),
            "{table} soft deletes"
        );
    }

    Ok(())
}

#[laravel::test]
async fn money_is_decimal_never_float(_app: Application) -> laravel::Result<()> {
    for (table, column) in [
        ("services", "price"),
        ("products", "price"),
        ("sales", "total"),
        ("sale_detail_products", "unit_price"),
        ("sale_detail_services", "unit_price"),
    ] {
        let kind = laravel::db::query!(
            "SELECT COLUMN_TYPE FROM information_schema.COLUMNS
             WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = {table} AND COLUMN_NAME = {column}"
        )
        .scalar::<String>()
        .await?;
        assert_eq!(kind.as_deref(), Some("decimal(10,2)"), "{table}.{column}");
    }

    Ok(())
}

#[laravel::test]
async fn foreign_keys_and_the_stock_check_are_enforced_by_the_database(_app: Application) -> laravel::Result<()> {
    let orphan = laravel::db::query!(
        "INSERT INTO products (name, price, stock, category_id, supplier_id) VALUES ('X', 1.00, 1, 999999, 999999)"
    )
    .insert()
    .await;
    assert!(orphan.is_err(), "a product needs a real category and supplier");

    let category = create!(Category { name: "Temp" }).await?;
    let supplier = create!(Supplier { name: "Temp" }).await?;
    let (category_id, supplier_id) = (category.id, supplier.id);
    let negative = laravel::db::query!(
        "INSERT INTO products (name, price, stock, category_id, supplier_id)
         VALUES ('Y', 1.00, -1, {category_id}, {supplier_id})"
    )
    .insert()
    .await;
    assert!(negative.is_err(), "stock cannot go below zero");

    Ok(())
}

#[laravel::test]
async fn active_scopes_hide_soft_deleted_rows_like_the_active_views(_app: Application) -> laravel::Result<()> {
    let all = count("sales").await?;
    let sale = Sale::query().filter(Sale::active()).first().await?.unwrap();
    let id = sale.id;
    laravel::db::query!("UPDATE sales SET deleted_at = NOW() WHERE id = {id}")
        .update()
        .await?;

    assert_eq!(Sale::query().filter(Sale::active()).count().await?, all - 1);
    assert_eq!(Reservation::query().filter(Reservation::active()).count().await?, 25);
    assert_eq!(Product::query().filter(Product::active()).count().await?, 25);
    assert_eq!(Service::query().filter(Service::active()).count().await?, 25);

    Ok(())
}

#[laravel::test]
async fn the_demo_data_is_seeded_with_roles_and_the_demo_password(_app: Application) -> laravel::Result<()> {
    for &table in TABLES {
        assert_eq!(count(table).await?, 25, "{table} has the 25 demo rows");
    }

    let roles = laravel::db::query!(
        "SELECT users.email, roles.name FROM users
         JOIN user_roles ON user_roles.user_id = users.id JOIN roles ON roles.id = user_roles.role_id
         WHERE users.email LIKE '%@example.com'"
    )
    .select()
    .await?;
    let has = |email: &str, role: &str| {
        roles
            .iter()
            .any(|r| r.try_get::<String>("email").unwrap() == email && r.try_get::<String>("name").unwrap() == role)
    };
    assert!(has("admin@example.com", "admin"));
    assert!(has("manager@example.com", "manager"));
    assert!(has("employee@example.com", "employee"));
    assert!(has("cashier@example.com", "cashier"));
    assert!(has("client@example.com", "client"));
    assert!(has("avery@example.com", "client"));
    assert_eq!(count("users").await?, 26, "25 demo users and the god user");

    let hash = laravel::db::query!("SELECT password FROM users WHERE email = 'admin@example.com'")
        .scalar::<String>()
        .await?
        .unwrap();
    assert!(laravel::hash::check(DEMO_PASSWORD, &hash).await);

    Ok(())
}

#[laravel::test]
async fn demo_sales_add_up_and_demo_stock_reflects_what_was_sold(_app: Application) -> laravel::Result<()> {
    let mismatched = laravel::db::query!(
        "SELECT COUNT(*) FROM sales WHERE total <> (
            COALESCE((SELECT SUM(quantity * unit_price) FROM sale_detail_products WHERE sale_id = sales.id), 0) +
            COALESCE((SELECT SUM(quantity * unit_price) FROM sale_detail_services WHERE sale_id = sales.id), 0))"
    )
    .scalar::<i64>()
    .await?
    .unwrap();
    assert_eq!(mismatched, 0);

    // The original trigger took each sold unit off the stock as the demo rows were inserted: 5 scissors sets, 2 sold.
    let scissors = Product::query()
        .filter(Product::name.eq("Scissors Set"))
        .first()
        .await?
        .unwrap();
    assert_eq!(scissors.stock, 3);
    let price: Decimal = "45.00".parse()?;
    assert_eq!(scissors.price, price);

    Ok(())
}
