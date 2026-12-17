# 0005. Use the package hooks instead of app-side workarounds

- Status: accepted
- Date: 2026-12-17

## Context

Two app-side workarounds waited for package features: `roles::ensure_a_role` ran on every request in `share_layout`
because registration fired no event, and the `soft_crud!` macro re-declared csgt-crud's nine handlers to soft-delete.
csgt-auth (`Registered`, its ADR 0005) and csgt-crud (`soft_deletes`, `combobox_with`, ADR 0007) now provide both.

## Decision

- A `#[listener]` on `csgt_auth::Registered` (`src/listeners/mod.rs`) calls `roles::give_client_role`. The event runs
  inside the register transaction, so a failure rolls the user back and no user exists without a role.
- Every panel `Crud` declares `.soft_deletes("deleted_at")` and uses `csgt_crud::handlers!`. The products form reads
  its categories and suppliers with `Field::combobox_with`, on every render.
- Route permissions stay on the `(Authenticate, Acl::new())` group (the handler path names the permission), so the
  `crud_routes!` closure is not needed.

## Consequences

`share_layout` no longer writes to the database. Users registered before this change already received their role from
the old hook. A user created any other way (seeder, `csgt:god`) must be given a role explicitly.
