//! The routes of the employee and admin panel. Each handler's path names its permission
//! (`inventory::products::edit` needs `inventory.products.edit`); see `src/sections.rs`.

use csgt_cancerbero::{Cancerbero, RoutePermission};
use laravel::prelude::*;

use crate::http::handlers::catalogs::services;
use crate::models::User;
use crate::http::handlers::inventory::{categories, products, restock, suppliers};

type Acl = Cancerbero<User>;

pub fn routes(route: &mut Router) {
    csgt_crud::crud_routes!(route, "/inventory/categories", categories);
    csgt_crud::crud_routes!(route, "/inventory/suppliers", suppliers);
    csgt_crud::crud_routes!(route, "/inventory/products", products);
    csgt_crud::crud_routes!(route, "/catalogs/services", services);

    route.get("/inventory/products/{id}/restock", restock::create)
        .permission(Acl::requires("inventory.restock.store"));
    route.post("/inventory/products/{id}/restock", restock::store);
}
