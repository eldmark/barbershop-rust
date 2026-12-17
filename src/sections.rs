//! The modules of the app: what the seeders write to the permission tables and what the menu shows.
//!
//! A module's permissions use the package's fixed vocabulary (`index`, `store`, `update`, ...) so the roles screen
//! can describe them. Actions that are not CRUD get a module of their own (`inventory.restock`, `operation.invoices`).

use csgt_cancerbero::{MenuPermission, Permissions, Section};

pub const SECTIONS: &[Section] = &[
    Section::new("Inicio", "Inicio", "index", 1000)
        .icon("fa fa-home")
        .permissions(Permissions::Index),
    // Headers group the sections below them in the menu.
    Section::new("Operación", "", "operation", 2000)
        .icon("fa fa-scissors")
        .permissions(Permissions::None),
    Section::new("Reservas", "Operación - Reservas", "operation.reservations", 100)
        .icon("fa fa-calendar-check")
        .parent("operation"),
    Section::new("Ventas", "Operación - Ventas", "operation.sales", 200)
        .icon("fa fa-cash-register")
        .parent("operation"),
    Section::new("Facturas", "Operación - Facturar", "operation.invoices", 300)
        .parent("operation")
        .permissions(Permissions::Custom(&["store"]))
        .menu_permission(MenuPermission::None),
    Section::new("Inventario", "", "inventory", 3000)
        .icon("fa fa-boxes-stacked")
        .permissions(Permissions::None),
    Section::new("Productos", "Inventario - Productos", "inventory.products", 100)
        .icon("fa fa-bottle-droplet")
        .parent("inventory"),
    Section::new("Reabastecer", "Inventario - Reabastecer", "inventory.restock", 150)
        .parent("inventory")
        .permissions(Permissions::Custom(&["store"]))
        .menu_permission(MenuPermission::None),
    Section::new("Categorías", "Inventario - Categorías", "inventory.categories", 200)
        .icon("fa fa-tags")
        .parent("inventory"),
    Section::new("Proveedores", "Inventario - Proveedores", "inventory.suppliers", 300)
        .icon("fa fa-truck")
        .parent("inventory"),
    Section::new("Catálogos", "", "catalogs", 4000)
        .icon("fa fa-book")
        .permissions(Permissions::None),
    Section::new("Servicios", "Catálogos - Servicios", "catalogs.services", 100)
        .icon("fa fa-scissors")
        .parent("catalogs"),
    Section::new("Usuarios", "Catálogos - Usuarios", "catalogs.users", 200)
        .icon("fa fa-users")
        .parent("catalogs"),
    Section::new("Roles", "Catálogos - Roles", "catalogs.roles", 300)
        .icon("fa fa-key")
        .parent("catalogs"),
    Section::new("Reportes", "Reportes - Panel", "reports.dashboard", 5000)
        .icon("fa fa-chart-line")
        .permissions(Permissions::Index),
    // The client portal: a client sees and cancels only their own reservations (the handlers enforce it).
    Section::new("Mis reservas", "Portal - Mis reservas", "portal.reservations", 6000)
        .icon("fa fa-calendar-days")
        .permissions(Permissions::Custom(&["index", "data", "create", "store", "update"])),
];
