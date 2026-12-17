//! The routes of the employee and admin panel. Each handler's path names its permission
//! (`inventory::products::edit` needs `inventory.products.edit`); see `src/sections.rs`.

use csgt_cancerbero::{Cancerbero, RoutePermission};
use laravel::prelude::*;

use crate::http::handlers::catalogs::services;
use crate::http::handlers::inventory::{categories, products, restock, suppliers};
use crate::http::handlers::operation::{invoices, reservations, sales};
use crate::http::handlers::reports::dashboard;
use crate::models::User;

type Acl = Cancerbero<User>;

pub fn routes(route: &mut Router) {
    csgt_crud::crud_routes!(route, "/inventory/categories", categories);
    csgt_crud::crud_routes!(route, "/inventory/suppliers", suppliers);
    csgt_crud::crud_routes!(route, "/inventory/products", products);
    csgt_crud::crud_routes!(route, "/catalogs/services", services);

    route
        .get("/inventory/products/{id}/restock", restock::create)
        .permission(Acl::requires("inventory.restock.store"));
    route.post("/inventory/products/{id}/restock", restock::store);

    // Reservations: the agenda, its actions (complete and cancel need `update`) and the list view.
    route.get("/operation/reservations", reservations::index);
    route.post("/operation/reservations", reservations::store);
    route
        .get("/operation/reservations/list", reservations::list)
        .permission(Acl::requires("operation.reservations.index"));
    route
        .post("/operation/reservations/list/data", reservations::list_data)
        .permission(Acl::requires("operation.reservations.data"));
    route.put("/operation/reservations/{id}", reservations::update);
    route
        .post("/operation/reservations/{id}/complete", reservations::complete)
        .permission(Acl::requires("operation.reservations.update"));
    route
        .post("/operation/reservations/{id}/cancel", reservations::cancel)
        .permission(Acl::requires("operation.reservations.update"));
    route.post("/operation/invoices", invoices::store);

    // Sales: created, viewed and voided, never edited.
    route.get("/operation/sales", sales::index);
    route.post("/operation/sales/data", sales::data);
    route.get("/operation/sales/create", sales::create);
    route.post("/operation/sales", sales::store);
    route.get("/operation/sales/{id}", sales::detail);
    route.delete("/operation/sales/{id}", sales::destroy);

    route.get("/reports/dashboard", dashboard::index);
}
