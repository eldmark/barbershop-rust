//! Reservations and sales, with their detail lines. `active()` replaces the original's `active_reservations` and
//! `active_sales` views.

use laravel::db::Condition;
use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, Time};
use serde::{Deserialize, Serialize};

use crate::models::{Product, Service, User};

/// `pending` until the cut is done (`completed`) or the client or staff gives it up (`cancelled`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReservationStatus {
    Pending,
    Completed,
    Cancelled,
}

#[model]
pub struct Reservation {
    pub id: u64,
    pub date: Date,
    pub time: Time,
    #[default]
    pub status: ReservationStatus,
    pub client_id: u64,
    pub employee_id: u64,
    pub service_id: u64,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to(foreign_key = "client_id")]
    pub client: BelongsTo<User>,
    #[belongs_to(foreign_key = "employee_id")]
    pub employee: BelongsTo<User>,
    #[belongs_to]
    pub service: BelongsTo<Service>,
}

#[model]
pub struct Sale {
    pub id: u64,
    pub date: Date,
    #[default]
    pub total: Decimal,
    pub client_id: Option<u64>,
    pub employee_id: u64,
    pub reservation_id: Option<u64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to(foreign_key = "client_id")]
    pub client: BelongsTo<Option<User>>,
    #[belongs_to(foreign_key = "employee_id")]
    pub employee: BelongsTo<User>,
    #[belongs_to]
    pub reservation: BelongsTo<Option<Reservation>>,
}

#[model]
pub struct SaleDetailProduct {
    pub id: u64,
    pub sale_id: u64,
    pub product_id: u64,
    pub quantity: i32,
    pub unit_price: Decimal,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub product: BelongsTo<Product>,
}

#[model]
pub struct SaleDetailService {
    pub id: u64,
    pub sale_id: u64,
    pub service_id: u64,
    pub quantity: i32,
    pub unit_price: Decimal,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub service: BelongsTo<Service>,
}

impl Reservation {
    /// Rows that are not soft-deleted.
    pub fn active() -> Condition {
        Reservation::deleted_at.is_null()
    }
}

impl Sale {
    /// Rows that are not soft-deleted.
    pub fn active() -> Condition {
        Sale::deleted_at.is_null()
    }
}
