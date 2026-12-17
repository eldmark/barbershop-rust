//! The business rules of the barbershop. They replace the PostgreSQL triggers and procedures of the original and the
//! rules in its TypeScript services; `docs/parity.md` maps each one. Every function that writes runs in a transaction.

pub mod availability;
pub mod inventory;
pub mod panel;
pub mod reservations;
pub mod sales;

use laravel::errors::Status;

use crate::models::ReservationStatus;

/// A rule that refused the operation. Each variant carries the HTTP status a handler answers with.
#[derive(Debug, thiserror::Error, Status)]
pub enum Error {
    #[error("{0} not found")]
    #[status(404)]
    NotFound(&'static str),

    #[error("Insufficient stock for {product}")]
    #[status(409)]
    InsufficientStock { product: String },

    #[error("Quantity must be positive")]
    #[status(422)]
    InvalidQuantity,

    #[error("A sale needs at least one product or service")]
    #[status(422)]
    EmptySale,

    #[error("A {from:?} reservation cannot become {to:?}")]
    #[status(409)]
    InvalidTransition {
        from: ReservationStatus,
        to: ReservationStatus,
    },

    #[error("The reservation already has a sale")]
    #[status(409)]
    AlreadyBilled,

    #[error("The user is not an employee")]
    #[status(422)]
    NotAnEmployee,

    #[error("The employee already has a reservation at that time")]
    #[status(409)]
    Overlap,
}
