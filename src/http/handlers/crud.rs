//! The CRUD screens of the panel. csgt-crud's `handlers!` deletes rows for good, and every table of this app is
//! soft-deleted (sold products, past reservations and invoices keep pointing at them), so `soft_crud!` makes the
//! same nine handlers with a `destroy` that sets `deleted_at`. The route middleware has already checked the
//! module's permission by the handler's name.

use laravel::db::{self, col, values};
use laravel::prelude::*;

/// Marks the row deleted and answers like csgt-crud's `destroy` (JSON `"ok"`, or a redirect to the list).
///
/// # Errors
///
/// `404` when the row does not exist or is already deleted.
pub async fn soft_delete(request: &Request, table: &'static str, id: &str) -> laravel::Result<Response> {
    let deleted = db::table(table)
        .filter(col("id").eq(id))
        .filter(col("deleted_at").is_null())
        .update(values! { deleted_at: laravel::now() })
        .await?;
    if deleted == 0 {
        return Err(laravel::abort_with(404, "There is no such record."));
    }

    request.session()?.flash("message", "Registro eliminado");
    request.session()?.flash("type", "warning");
    if request.wants_json() {
        return Ok(Json("ok").into_response());
    }
    let list = request.path().rsplit_once('/').map_or("/", |(parent, _)| parent);

    Ok(Redirect::to(list).into_response())
}

/// `soft_crud!(crud, "products")`: the nine handlers of a module, where `crud` is an `async fn` that builds the
/// `Crud` (so a form can read its options from the database) and `"products"` is the table that `destroy` marks.
macro_rules! soft_crud {
    ($declare:path, $table:literal) => {
        pub async fn index(request: ::laravel::http::Request) -> ::laravel::Result<::laravel::http::Response> {
            $declare().await?.index(&request).await
        }

        pub async fn create(request: ::laravel::http::Request) -> ::laravel::Result<::laravel::http::Response> {
            $declare().await?.create(&request).await
        }

        pub async fn store(request: ::laravel::http::Request) -> ::laravel::Result<::laravel::http::Response> {
            $declare().await?.store(&request).await
        }

        pub async fn data(request: ::laravel::http::Request) -> ::laravel::Result<::laravel::http::Response> {
            $declare().await?.data(&request).await
        }

        pub async fn show(
            ::laravel::routing::Params(id): ::laravel::routing::Params<String>,
            request: ::laravel::http::Request,
        ) -> ::laravel::Result<::laravel::http::Response> {
            $declare().await?.show(&request, &id).await
        }

        pub async fn edit(
            ::laravel::routing::Params(id): ::laravel::routing::Params<String>,
            request: ::laravel::http::Request,
        ) -> ::laravel::Result<::laravel::http::Response> {
            $declare().await?.edit(&request, &id).await
        }

        pub async fn detail(
            ::laravel::routing::Params(id): ::laravel::routing::Params<String>,
            request: ::laravel::http::Request,
        ) -> ::laravel::Result<::laravel::http::Response> {
            $declare().await?.detail(&request, &id).await
        }

        pub async fn update(
            ::laravel::routing::Params(id): ::laravel::routing::Params<String>,
            request: ::laravel::http::Request,
        ) -> ::laravel::Result<::laravel::http::Response> {
            $declare().await?.update(&request, &id).await
        }

        pub async fn destroy(
            ::laravel::routing::Params(id): ::laravel::routing::Params<String>,
            request: ::laravel::http::Request,
        ) -> ::laravel::Result<::laravel::http::Response> {
            $crate::http::handlers::crud::soft_delete(&request, $table, &id).await
        }
    };
}

pub(crate) use soft_crud;

/// Whether the logged-in user holds `permission` (the buttons a page shows follow it; the routes enforce it).
///
/// # Errors
///
/// Fails when the permission tables can't be read.
pub async fn can(request: &Request, permission: &str) -> laravel::Result<bool> {
    csgt_cancerbero::Cancerbero::<crate::models::User>::can(request, permission).await
}
