//! Helpers shared by the CRUD screens of the panel. Each module declares its `Crud` with `soft_deletes` (every
//! table of this app keeps its rows: sold products, past reservations and invoices point at them) and
//! `csgt_crud::handlers!`; the route middleware checks the module's permission by the handler's name.

use laravel::prelude::*;

/// Whether the logged-in user holds `permission` (the buttons a page shows follow it; the routes enforce it).
///
/// # Errors
///
/// Fails when the permission tables can't be read.
pub async fn can(request: &Request, permission: &str) -> laravel::Result<bool> {
    csgt_cancerbero::Cancerbero::<crate::models::User>::can(request, permission).await
}
