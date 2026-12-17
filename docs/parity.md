# Parity with the original

Where each rule of `eldmark/db_barbershop` (PostgreSQL `db/init.sql`, Elysia route guards and TypeScript services) lives in this app, and the test that proves it. Services are in `src/services/`; every one that writes runs in a transaction (`laravel::db::transaction`). Tests are in `tests/`.

## Business rules

| Original rule | Source | Rust home | Test |
|---|---|---|---|
| Selling a product takes the quantity off its stock | trigger `trg_update_stock_after_sale` / `fn_update_stock` | `services::sales::create`: one `UPDATE products SET stock = stock - ? WHERE id = ? AND stock >= ?` | `a_sale_takes_stock_off_and_totals_products_and_services_at_catalog_prices` |
| A sale fails when the product does not exist (`Product not found`) | `sp_create_sale` | `sales::create` returns `Error::NotFound("product")`; also for a soft-deleted product, and `NotFound("service")` | `an_unknown_or_deleted_product_or_service_is_not_found` |
| A sale fails without enough stock (`Insufficient stock`) and writes nothing | `sp_create_sale` (exception + rollback) | `sales::create`: `Error::InsufficientStock`; the conditional `UPDATE` is check and decrement at once, so two sales cannot take the last unit; the transaction rolls back every earlier line | `a_sale_without_enough_stock_fails_and_writes_nothing`, `one_line_without_stock_rolls_back_the_lines_before_it`, `selling_exactly_the_stock_leaves_zero` |
| A sale's total is the sum of its lines | `sp_create_sale` (`qty * price`), `sp_generate_invoice` | `sales::create` ends with `sales::generate_invoice` | same as the first row |
| Generate the invoice: total = sum of product and service lines, stored on the sale | `sp_generate_invoice` | `sales::generate_invoice` | `generate_invoice_recomputes_the_total_from_the_lines`, `generate_invoice_of_an_unknown_sale_is_not_found` |
| A sale paying a reservation completes it | `createSale` in `sale.service.ts` (`CALL pr_complete_reservation`) | `sales::create` calls `reservations::complete` inside the same transaction | `a_sale_from_a_pending_reservation_completes_it` |
| Invoice from a reservation | the flow of `createSale` with `id_reservation` | `sales::invoice_reservation`: a sale with the reservation's service, client and employee | `invoicing_a_reservation_sells_its_service_and_completes_it` |
| Complete a reservation | `sp_complete_reservation` / `pr_complete_reservation` | `reservations::complete` | `a_pending_reservation_can_be_completed_or_cancelled` |
| Cancel a reservation | `sp_cancel_reservation` | `reservations::cancel` | same |
| Reservations that are soft-deleted are ignored | `WHERE deleted_at IS NULL` in both procedures | `Reservation::active()` in `reservations::pending`; a deleted one is `NotFound("reservation")` | `completing_or_cancelling_an_unknown_or_deleted_reservation_is_not_found` |
| Restock a product (`Quantity must be positive`, `Product not found`) | `sp_restock_product` | `inventory::restock` | `tests/inventory.rs` (3 tests) |
| `active_users`, `active_sales`, `active_reservations` views | views | `Sale::active()`, `Reservation::active()`, and the same on Category, Supplier, Service, Product (`deleted_at IS NULL`); users are not soft-deleted, they are deactivated (`users.active`) | `active_scopes_hide_soft_deleted_rows_like_the_active_views` |
| `reservation.status` is one of pending, completed, cancelled | `CHECK` constraint | `enumeration` column and the `ReservationStatus` enum | `tests/schema.rs` |
| Foreign keys and `DECIMAL(10,2)` money | table definitions | migrations in `database/migrations/`; `stock >= 0` is also a `CHECK` | `foreign_keys_and_the_stock_check_are_enforced_by_the_database`, `money_is_decimal_never_float` |
| Demo data | `INSERT`s of `init.sql` | `database/seeders/demo.rs` (needs `DEMO_PASSWORD`) | `tests/schema.rs` (demo tests) |

## Behavior that changed on purpose

| Original | Now | Why |
|---|---|---|
| Nothing stopped two reservations for the same barber at the same time | `reservations::book` and `reschedule` return `Error::Overlap` when the employee has a live (not cancelled, not deleted) reservation sharing any minute that day. Back to back is allowed. Locking the employee's row serializes concurrent bookings | A requirement of the rewrite. Needs a length, so `services.duration_minutes` is new (default 30) |
| Complete and cancel were unconditional `UPDATE`s: a cancelled reservation could be completed, an unknown id did nothing | State machine: only `pending` can become `completed` or `cancelled`; anything else is `InvalidTransition` (409), an unknown id is `NotFound` (404) | A finished reservation must stay finished; a silent no-op hides bugs |
| The client sent `unit_price` and `total` | Prices come from the catalog, the total is computed | A client must not set what it pays |
| A sale with no lines, or a quantity of zero or less, was accepted | `EmptySale`, `InvalidQuantity` (422) | |
| A reservation could be billed any number of times | Billing completes it, and only a pending one can be billed | Same state machine |
| `deleteSale` removed the lines and the sale and kept the stock taken off | Not ported in B2: the sale screen (B3) will soft-delete and decide about stock. See "Open" below | |

## Roles and permissions

| Original | Now |
|---|---|
| `user_account`, `app_session`, JWT | `users` and database sessions (csgt-auth) |
| `role`, `permission`, `user_role`, `role_permission` | cancerbero `roles`, `module_permissions`, `user_roles`, `role_module_permissions`; the matrix is `src/roles.rs` |
| `createRoleGuard(["admin"])`, `["admin_role", "manager_role"]`, `["employee", "admin"]`, `["admin", "employee"]` | Permissions per module, checked by the `Cancerbero` route middleware |
| PostgreSQL `GRANT`s per role | Same matrix: manager restocks and invoices, employee and cashier create sales, cashier invoices, client books |
| `/auth/register` gave the client role | `/register` is on and `roles::ensure_a_role` gives the client role on the user's first request |

The 20 extra roles and 25 permissions of the demo data (`barber_senior`, `view_dashboard`, ...) had no checks anywhere and are not ported.

## Matrix

| Module | admin | manager | employee | cashier | client |
|---|---|---|---|---|---|
| `reports.dashboard` | all | index | | | |
| `operation.reservations` | all | read | read, create, edit, complete/cancel (`update`) | read | |
| `operation.sales` | all | read | read, create | read, create | |
| `operation.invoices` (`store`) | yes | yes | | yes | |
| `inventory.products` | all | all | read | read | |
| `inventory.restock` (`store`) | yes | yes | | | |
| `inventory.categories`, `inventory.suppliers` | all | read | | | |
| `catalogs.services` | all | all | read | read | |
| `catalogs.users` | all | | read | | |
| `catalogs.roles` | all | | | | |
| `portal.reservations` | all | | | | index, create, update (own only) |

## Open

- Voiding a sale (the original's `deleteSale`, `softDeleteSale`, `restoreSale`) is not a service yet; whether it returns stock is a decision for B3.
- The client portal's "own reservations only" rule is enforced by the B4 handlers; `portal.reservations` grants the module.
