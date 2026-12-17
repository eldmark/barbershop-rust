---
name: using-csgt-cancerbero
description: How to use csgt-cancerbero in a Laravel for Rust application. Role-based access control for CSGT apps: modules, permissions, roles and a route permission middleware. Load it before writing code that touches this package.
---

# Using csgt-cancerbero

Role-based access control for CSGT apps: modules, permissions, roles and a route permission middleware. MySQL only. Feature `menu` adds the role menu (needs `csgt-menu`); feature `crud` binds permissions for `csgt-crud`.

## Install

```toml
[dependencies]
csgt-cancerbero = { git = "https://github.com/softlogic-gt/cancerbero-rust", tag = "v0.3.0" }
```

```rust
.with_providers(|providers| {
    providers.add(csgt_cancerbero::CancerberoServiceProvider);
})
```

The app needs its own `users` table (`bigint unsigned id`, created before `2014_12_15_000001`) and a session guard for its `User`. `migrate` then creates `modules`, `permissions`, `module_permissions`, `roles`, `role_module_permissions`, `user_roles`, `password_histories`, `menus` and `users.active`, in the shape of a `csgt/cancerbero` 8.x database.

## API

```rust
use csgt_cancerbero::{Cancerbero, RoutePermission};
use laravel::auth::Authenticate;

type Acl = Cancerbero<User>; // name the app's user type once

// Middleware: Authenticate first, then Acl. The permission is the handler path
// without CANCERBERO_HANDLER_PREFIX (default `app::http::handlers::`), `::` as `.`:
// app::http::handlers::catalogs::users::edit -> catalogs.users.edit
route.middleware((Authenticate, Acl::new())).group(|route| {
    route.get("/catalogs/users", users::index);
    // Declared names win over the rule: hyphens, names off the folder, other crates, shared permissions.
    route.get("/catalogs/user-roles", user_roles::index).permission(Acl::requires("catalogs.user-roles.index"));
});

// In handlers (all async, take &Request, guests are never allowed):
Acl::can(&request, "catalogs.users.destroy").await?;       // bool
Acl::crud_permissions(&request, "catalogs.users").await?;  // CrudPermissions { create, update, destroy }
Acl::is_god(&request).await?;                              // has role CANCERBERO_GOD_ROLE (default 1)
Acl::god_role();                                           // u64
```

- Denied: `401`, message `Missing permission (catalogs.users.edit)` in the JSON body (HTML error pages show only `401 Unauthorized`). Guests get `401 Unauthenticated.` with no name.
- A route with no name from the rule (closure, handler outside the prefix) and no `.permission(..)` is denied: declare it.
- `can` does not special-case the god role; grant it permissions like any role.
- Models in `csgt_cancerbero::models`: `Role`, `RoleModulePermission`, `UserRole` (by `id`); `Module`, `Permission`, `ModulePermission` (by `name`).
- Full guide: `docs/usage.md`.

## Sections and seeders

```rust
use csgt_cancerbero::{Permissions, Section};

// CsgtModule + Sections.php: a constant. `Section::new(name, description, module, menu_order)` has all
// permissions (ALL) and a menu entry for `<module>.index`.
pub const SECTIONS: &[Section] = &[
    Section::new("Catálogos", "", "catalogs", 2000).icon("fa fa-book").permissions(Permissions::None), // header
    Section::new("Usuarios", "Catálogos - Usuarios", "catalogs.users", 100).parent("catalogs"),
];

#[seeder(default)] async fn database() -> laravel::Result<()> { csgt_cancerbero::seed::all(SECTIONS).await }
#[seeder]          async fn god() -> laravel::Result<()>      { csgt_cancerbero::seed::god().await }
```

- `Permissions`: `All`, `Index`, `Report`, `Custom(&[..])`, `None`. `.menu_permission(MenuPermission::None)` drops the entry.
- `seed::{modules, permissions, module_permissions, menus}` replace their table. `seed::all` also calls `invalidate_menus()`. `god` needs role `CANCERBERO_GOD_ROLE` to exist. 

## Initial god user

`laravel csgt:god --init` writes `CSGT_GOD_ENABLED`, `CSGT_GOD_EMAIL` (default `sl@<slug of APP_NAME>.com.gt`) and a random `CSGT_GOD_PASSWORD` into `.env` (never printed; `--rotate` replaces it). `seed::god_user()` then creates roles 1 and 2, the user, its role and the god grants, idempotently; `CSGT_GOD_ENABLED=false` makes it inactive (`god::is_active(id)`; login must reject inactive users). Never print or log the password.

## CRUD permissions (feature `crud`)

Bind after `CrudServiceProvider`: `app.singleton_as(async |_| Ok(Arc::new(CancerberoPermissions::<User>::new()) as Arc<dyn csgt_crud::Permissions>));`. A CRUD of module `catalogs.clients` shows and allows `catalogs.clients.create|update|destroy` of the user's roles (`403` otherwise); god role: all; guest: none.

## Role menu (feature `menu`)

```rust
let nodes = Cancerbero::<User>::menu_nodes(&request, |route| url_for(route), |name| t(name)).await?; // for <csgt-layout :menu>
csgt_cancerbero::menu::nodes(user_id, Some("catalogs.users.edit"), url, label).await?;              // same, by id
csgt_cancerbero::menu::menu_for_role(user_id).await?;                                                // rows, uncached
csgt_cancerbero::invalidate_menus().await?; // after editing roles, user_roles, role_module_permissions, menus
```

Cached per user; a broken menu is logged and empty. Use the `database` or `redis` cache store, not `memory`, in production.

## Adopting a PHP database

`laravel csgt:adopt` records the package's migrations as run after checking that the tables are what PHP left; otherwise it lists the differences and exits `1`.

## Coming from PHP

[`docs/parity.md`](../../../docs/parity.md) maps each `csgt/cancerbero` call to its Rust equivalent.
