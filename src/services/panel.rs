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
                reservations.employee_id, clients.name AS client, services.name AS service, services.duration_minutes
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

/// A sale with its lines.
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
        "SELECT sales.id, CAST(sales.date AS CHAR) AS date, sales.total, clients.name AS client,
                clients.email AS client_email, employees.name AS employee, sales.reservation_id,
                sales.deleted_at IS NOT NULL AS voided
         FROM sales JOIN users clients ON clients.id = sales.client_id JOIN users employees ON employees.id = sales.employee_id
         WHERE sales.id = {id}"
    )
    .select_one_as::<SaleHeader>()
    .await?
    else {
        return Ok(None);
    };
    let products = db::query!(
        "SELECT products.name, lines.quantity, lines.unit_price, lines.quantity * lines.unit_price AS subtotal
         FROM sale_detail_products lines JOIN products ON products.id = lines.product_id
         WHERE lines.sale_id = {id} ORDER BY lines.id"
    )
    .select_as::<SaleLine>()
    .await?;
    let services = db::query!(
        "SELECT services.name, lines.quantity, lines.unit_price, lines.quantity * lines.unit_price AS subtotal
         FROM sale_detail_services lines JOIN services ON services.id = lines.service_id
         WHERE lines.sale_id = {id} ORDER BY lines.id"
    )
    .select_as::<SaleLine>()
    .await?;

    Ok(Some(SaleView {
        sale,
        products,
        services,
    }))
}
