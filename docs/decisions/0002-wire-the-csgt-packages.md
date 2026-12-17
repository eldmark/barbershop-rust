# 0002. How the template wires the CSGT packages

- Status: accepted
- Date: 2026-12-17

## Context

A new app needs login, roles, menu, CRUD screens and the admin screens working together. Each package documents what the app adds; the template does it once.

## Decision

- **Providers**, in order: csgt-cancerbero, csgt-crud, csgt-auth, the admin screens of csgt-utils, then `AppServices`, which binds `csgt_crud::Permissions` to `CancerberoPermissions<User>` (it must come after `CrudServiceProvider`).
- **Routes**: the authenticated group is `(Authenticate, Cancerbero::<User>::new())`, so a handler `app::http::handlers::catalogs::clients::edit` needs `catalogs.clients.edit`. The home page declares `index.index`. `csgt_utils::admin::routes::<User>` declares its own permissions. `/` redirects to `/home`, which sends guests to the login screen: the app has no public pages.
- **Layout data**: the `share_layout` web middleware shares `user` and `menu` (`Cancerbero::menu_nodes`) with every view, because `layouts/app.html` is also the layout of the auth, CRUD and admin pages, which no handler of the app renders.
- **Modules**: `src/sections.rs` holds the `Section`s (Inicio, Catálogos, Clientes, Usuarios, Roles). The default seeder runs `seed::all` then `seed::god_user`, in that order, because the god user is granted the permissions that exist when it is seeded.
- **God user**: `scripts/setup.sh` runs `csgt:god --init` (which writes `CSGT_GOD_*` to `.env` and never prints the password), then `db:seed`. Nothing in the repository holds a password; tests use a fixed password that exists only in `src/testing.rs`.
- **Registration is off** (`AUTH_REGISTER=false` in `.env.example` and in the tests): internal systems create users from the admin screens.
- **Vue components** of csgt-crud and csgt-utils are published into `resources/js/vendor/` and committed, so `npm run build` and the Docker build need no Rust step. `scripts/setup.sh` refreshes them (`crud:publish`, `admin:publish`; add `--force` to replace edited copies).
- **Skills**: `scripts/sync-skills.sh` copies each package's `using-csgt-*` skill; run it after updating a package.

## Consequences

- The template depends on git `main` of every package, and `main` carries the code only after each package's PR is merged. Until then the meta workspace `[patch]` entries (or a local mirror) are needed to build it.
- A new module needs three edits: its `Section`, a handler module with `csgt_crud::handlers!`, and its `crud_routes!` line; then `laravel db:seed`.
