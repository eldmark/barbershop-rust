//! Fixtures for the rule tests: a barbershop with just what a test needs.
#![allow(dead_code)]

use app::models::{Category, Product, Service, Supplier, User};
use laravel::model::create;
use laravel::numeric::Decimal;

pub fn money(text: &str) -> Decimal {
    text.parse().unwrap()
}

pub async fn user(email: &str) -> User {
    create!(User {
        name: email,
        email,
        password: "password"
    })
    .await
    .unwrap()
}

/// A user who holds the given role (seeded with the test database).
pub async fn user_with_role(email: &str, role: &str) -> User {
    let user = user(email).await;
    let user_id = user.id;
    laravel::db::query!(
        "INSERT INTO user_roles (user_id, role_id, created_at, updated_at)
         SELECT {user_id}, id, NOW(6), NOW(6) FROM roles WHERE name = {role}"
    )
    .statement()
    .await
    .unwrap();
    user
}

pub const ROLES: [&str; 5] = ["admin", "manager", "employee", "cashier", "client"];

/// One user per role, in the order of `ROLES`.
pub async fn staff() -> Vec<(&'static str, User)> {
    let mut users = Vec::new();
    for role in ROLES {
        users.push((role, user_with_role(&format!("{role}@x.com"), role).await));
    }
    users
}

/// A user who may be booked: bookings require the `employee` role.
pub async fn employee(email: &str) -> User {
    user_with_role(email, "employee").await
}

pub async fn product(name: &str, price: &str, stock: i32) -> Product {
    let category = create!(Category { name: "Cat" }).await.unwrap();
    let supplier = create!(Supplier { name: "Sup" }).await.unwrap();
    create!(Product {
        name,
        price: money(price),
        stock,
        category_id: category.id,
        supplier_id: supplier.id
    })
    .await
    .unwrap()
}

pub async fn service(name: &str, price: &str, minutes: u32) -> Service {
    create!(Service {
        name,
        price: money(price),
        duration_minutes: minutes
    })
    .await
    .unwrap()
}

pub async fn stock_of(product: &Product) -> i32 {
    Product::query()
        .filter(Product::id.eq(product.id))
        .first()
        .await
        .unwrap()
        .unwrap()
        .stock
}
