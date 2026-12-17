//! The catalog: categories, suppliers, services and products. Rows are soft-deleted; `active()` is the
//! `deleted_at IS NULL` filter that the original's `active_*` views applied.

use laravel::db::Condition;
use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

#[model]
pub struct Category {
    pub id: u64,
    pub name: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,
}

#[model]
pub struct Supplier {
    pub id: u64,
    pub name: String,
    pub contact: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,
}

#[model]
pub struct Service {
    pub id: u64,
    pub name: String,
    pub price: Decimal,
    #[default]
    pub duration_minutes: u32,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,
}

#[model]
pub struct Product {
    pub id: u64,
    pub name: String,
    pub price: Decimal,
    pub stock: i32,
    #[default]
    pub min_stock: i32,
    pub category_id: u64,
    pub supplier_id: u64,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub category: BelongsTo<Category>,
    #[belongs_to]
    pub supplier: BelongsTo<Supplier>,
}

macro_rules! active {
    ($($model:ident),*) => {$(
        impl $model {
            /// Rows that are not soft-deleted.
            pub fn active() -> Condition {
                $model::deleted_at.is_null()
            }
        }
    )*};
}

active!(Category, Supplier, Service, Product);
