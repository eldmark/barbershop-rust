//! Read models of the panel screens: what a page needs, in one query each. They only read.

use laravel::db::{self, FromRow};
use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use serde::Serialize;

/// A user who may be booked or who books: just what a picker needs.
#[derive(Debug, Serialize, FromRow)]
pub struct Person {
    pub id: u64,
    pub name: String,
}

/// A reservation block of the agenda.
#[derive(Debug, Serialize, FromRow)]
pub struct AgendaBlock {
    pub id: u64,
    pub time: String,
    pub status: String,
    pub employee_id: u64,
    pub client: String,
    pub service: String,
    pub duration_minutes: u32,
    /// Can be billed now: pending, or completed with no live sale.
    pub billable: bool,
}

/// Active users who hold `role`, by name.
///
/// # Errors
///
/// Fails when the database does.
pub async fn people_with_role(role: &str) -> laravel::Result<Vec<Person>> {
    db::query!(
        "SELECT DISTINCT users.id, users.name FROM users
         JOIN user_roles ON user_roles.user_id = users.id JOIN roles ON roles.id = user_roles.role_id
         WHERE roles.name = {role} AND users.active = 1 ORDER BY users.name, users.id"
    )
    .select_as::<Person>()
    .await
}

/// The live reservations of a day, by time. Cancelled ones are listed too: the agenda shows them struck through.
///
/// # Errors
///
/// Fails when the database does.
pub async fn agenda(date: Date) -> laravel::Result<Vec<AgendaBlock>> {
    db::query!(
        "SELECT reservations.id, TIME_FORMAT(reservations.time, '%H:%i') AS time, reservations.status,
                reservations.employee_id, clients.name AS client, services.name AS service, services.duration_minutes,
                (reservations.status = 'pending' OR (reservations.status = 'completed' AND NOT EXISTS (
                    SELECT 1 FROM sales WHERE sales.reservation_id = reservations.id AND sales.deleted_at IS NULL))) AS billable
         FROM reservations
         JOIN users clients ON clients.id = reservations.client_id
         JOIN services ON services.id = reservations.service_id
         WHERE reservations.date = {date} AND reservations.deleted_at IS NULL
         ORDER BY reservations.time, reservations.id"
    )
    .select_as::<AgendaBlock>()
    .await
}

/// The live catalog rows (`id`, `name`, `price`) for the sale form's pickers.
#[derive(Debug, Serialize, FromRow)]
pub struct Priced {
    pub id: u64,
    pub name: String,
    pub price: Decimal,
    pub stock: Option<i32>,
}

/// Products in stock order, with their stock.
///
/// # Errors
///
/// Fails when the database does.
pub async fn products() -> laravel::Result<Vec<Priced>> {
    db::query!("SELECT id, name, price, stock FROM products WHERE deleted_at IS NULL ORDER BY name")
        .select_as::<Priced>()
        .await
}

/// Services by name.
///
/// # Errors
///
/// Fails when the database does.
pub async fn services() -> laravel::Result<Vec<Priced>> {
    db::query!("SELECT id, name, price, NULL AS stock FROM services WHERE deleted_at IS NULL ORDER BY name")
        .select_as::<Priced>()
        .await
}

/// One sale with who sold it and to whom.
#[derive(Debug, Serialize, FromRow)]
pub struct SaleHeader {
    pub id: u64,
    pub date: String,
    pub total: Decimal,
    pub client: String,
    pub client_email: String,
    pub employee: String,
    pub reservation_id: Option<u64>,
    pub voided: bool,
}

/// A line of a sale, product or service.
#[derive(Debug, Serialize, FromRow)]
pub struct SaleLine {
    pub name: String,
    pub quantity: i32,
    pub unit_price: Decimal,
    pub subtotal: Decimal,
}

/// A sale with its item.
#[derive(Debug, Serialize)]
pub struct SaleView {
    pub sale: SaleHeader,
    pub products: Vec<SaleLine>,
    pub services: Vec<SaleLine>,
}

/// The invoice view of a sale, voided ones included (flagged).
///
/// # Errors
///
/// Fails when the database does.
pub async fn sale(id: u64) -> laravel::Result<Option<SaleView>> {
    let Some(sale) = db::query!(
        "SELECT sales.id, CAST(sales.date AS CHAR) AS date, sales.total, COALESCE(clients.name, 'Consumidor final') AS client,
                COALESCE(clients.email, '') AS client_email, employees.name AS employee, sales.reservation_id,
                sales.deleted_at IS NOT NULL AS voided
         FROM sales LEFT JOIN users clients ON clients.id = sales.client_id JOIN users employees ON employees.id = sales.employee_id
         WHERE sales.id = {id}"
    )
    .select_one_as::<SaleHeader>()
    .await?
    else {
        return Ok(None);
    };
    let products = db::query!(
        "SELECT products.name, item.quantity, item.unit_price, item.quantity * item.unit_price AS subtotal
         FROM sale_detail_products item JOIN products ON products.id = item.product_id
         WHERE item.sale_id = {id} ORDER BY item.id"
    )
    .select_as::<SaleLine>()
    .await?;
    let services = db::query!(
        "SELECT services.name, item.quantity, item.unit_price, item.quantity * item.unit_price AS subtotal
         FROM sale_detail_services item JOIN services ON services.id = item.service_id
         WHERE item.sale_id = {id} ORDER BY item.id"
    )
    .select_as::<SaleLine>()
    .await?;

    Ok(Some(SaleView {
        sale,
        products,
        services,
    }))
}

#[derive(Debug, Serialize, FromRow)]
/// A product with `stock` at or under its own `min_stock` is low.
pub struct LowStock {
    pub name: String,
    pub stock: i32,
    pub min_stock: i32,
}

/// Something sold, with the units sold over the window.
#[derive(Debug, Serialize, FromRow)]
pub struct Ranked {
    pub name: String,
    pub units: i64,
}

#[derive(Debug, Serialize, FromRow)]
pub struct DayRevenue {
    pub date: String,
    pub total: Decimal,
}

/// What the dashboard shows for one day.
#[derive(Debug, Serialize)]
pub struct Dashboard {
    pub date: String,
    pub revenue_today: Decimal,
    pub sales_today: i64,
    /// Today's reservations that are not cancelled.
    pub reservations_today: i64,
    /// Today's reservations still waiting.
    pub pending_today: i64,
    pub low_stock_count: i64,
    /// The ten lowest.
    pub low_stock: Vec<LowStock>,
    /// The five best sellers of the last 30 days.
    pub top_products: Vec<Ranked>,
    pub top_services: Vec<Ranked>,
    /// The last 14 days, today last, with zeros for quiet days.
    pub revenue_days: Vec<DayRevenue>,
}

/// The dashboard of `today`. Voided sales never count.
///
/// # Errors
///
/// Fails when the database does.
pub async fn dashboard(today: Date) -> laravel::Result<Dashboard> {
    let revenue_today =
        db::query!("SELECT COALESCE(SUM(total), 0) FROM sales WHERE date = {today} AND deleted_at IS NULL")
            .scalar::<Decimal>()
            .await?
            .unwrap_or_default();
    let sales_today = db::query!("SELECT COUNT(*) FROM sales WHERE date = {today} AND deleted_at IS NULL")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    let reservations_today = db::query!(
        "SELECT COUNT(*) FROM reservations WHERE date = {today} AND deleted_at IS NULL AND status <> 'cancelled'"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);
    let pending_today = db::query!(
        "SELECT COUNT(*) FROM reservations WHERE date = {today} AND deleted_at IS NULL AND status = 'pending'"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);
    let low_stock_count = db::query!("SELECT COUNT(*) FROM products WHERE deleted_at IS NULL AND stock <= min_stock")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    let low_stock = db::query!(
        "SELECT name, stock, min_stock FROM products WHERE deleted_at IS NULL AND stock <= min_stock
         ORDER BY stock, name LIMIT 10"
    )
    .select_as::<LowStock>()
    .await?;
    let top_products = db::query!(
        "SELECT products.name, CAST(SUM(item.quantity) AS SIGNED) AS units FROM sale_detail_products item
         JOIN sales ON sales.id = item.sale_id AND sales.deleted_at IS NULL
              AND sales.date > DATE_SUB({today}, INTERVAL 30 DAY) AND sales.date <= {today}
         JOIN products ON products.id = item.product_id
         GROUP BY products.id, products.name ORDER BY units DESC, products.name LIMIT 5"
    )
    .select_as::<Ranked>()
    .await?;
    let top_services = db::query!(
        "SELECT services.name, CAST(SUM(item.quantity) AS SIGNED) AS units FROM sale_detail_services item
         JOIN sales ON sales.id = item.sale_id AND sales.deleted_at IS NULL
              AND sales.date > DATE_SUB({today}, INTERVAL 30 DAY) AND sales.date <= {today}
         JOIN services ON services.id = item.service_id
         GROUP BY services.id, services.name ORDER BY units DESC, services.name LIMIT 5"
    )
    .select_as::<Ranked>()
    .await?;
    let revenue_days = db::query!(
        "WITH RECURSIVE days (day) AS (
             SELECT DATE(DATE_SUB({today}, INTERVAL 13 DAY))
             UNION ALL SELECT DATE(DATE_ADD(day, INTERVAL 1 DAY)) FROM days WHERE day < {today}
         )
         SELECT DATE_FORMAT(days.day, '%Y-%m-%d') AS date, CAST(COALESCE(SUM(sales.total), 0) AS DECIMAL(12, 2)) AS total
         FROM days LEFT JOIN sales ON sales.date = days.day AND sales.deleted_at IS NULL
         GROUP BY days.day ORDER BY days.day"
    )
    .select_as::<DayRevenue>()
    .await?;

    Ok(Dashboard {
        date: today.to_string(),
        revenue_today,
        sales_today,
        reservations_today,
        pending_today,
        low_stock_count,
        low_stock,
        top_products,
        top_services,
        revenue_days,
    })
}
