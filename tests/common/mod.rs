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
