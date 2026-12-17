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
| Invoice from a reservation | the flow of `createSale` with `id_reservation` | `sales::invoice_reservation`: a sale with the reservation's service, client and employee. **Deliberate difference:** it bills a pending reservation (completing it) and also a completed one that has no live sale (it stays completed); a completed one with a live sale is `AlreadyBilled` (409), a cancelled one `InvalidTransition`; a voided sale makes it billable again. The reservation row is locked `FOR UPDATE`, so two concurrent bills cannot both win. See `docs/decisions/0004-bill-completed-unbilled-reservations.md` | `invoicing_a_reservation_sells_its_service_and_completes_it`, `a_completed_reservation_without_a_sale_can_still_be_billed`, `a_completed_reservation_with_a_live_sale_is_not_billed_twice`, `a_reservation_whose_sale_was_voided_can_be_billed_again`, `a_completed_unbilled_reservation_is_billed_over_http_once`, `two_bills_of_the_same_reservation_never_both_win` |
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
| `deleteSale` hard-deleted the lines and the sale and never gave the stock back | `sales::void`: soft-deletes the sale and puts every product line's quantity back on the stock in one transaction (also when the product was deleted since); the lines stay. Only `admin` and `manager` (`operation.sales.destroy`), from the invoice view or the list's delete button. A voided sale leaves the list and the dashboard; its invoice stays viewable, flagged "Anulada". A reservation the sale had completed stays completed | Hard deletion lost the record and leaked stock. Tests: `voiding_a_sale_*` in `tests/sales.rs`, `only_admin_and_manager_void_a_sale_and_the_stock_comes_back` in `tests/panel_sales.rs` |
| Any user id could be a reservation's employee | Booking and rescheduling need the chosen user to hold the `employee` role: `NotAnEmployee`, 422 | Tests: `only_a_user_with_the_employee_role_can_be_booked`, `rescheduling_to_a_user_without_the_employee_role_is_refused` |
| `DELETE` on catalog rows (categories, suppliers, services, products) | Soft delete (`deleted_at`), never `DELETE`: sold products and past sales keep pointing at them. each panel `Crud` declares `soft_deletes("deleted_at")`, so `destroy` sets the column and the listing and `show`/`edit`/`update` skip the row | `deleting_a_product_that_was_sold_does_not_hit_the_foreign_keys` |
| A product form could set `stock` | `stock` is not a form field: a new product starts at 0 (migration `default_product_stock`) and only sales, voids and `inventory.restock` change it | `the_product_form_offers_live_categories_and_suppliers_and_never_writes_stock` |
| A sale always had a client | `sales.client_id` is nullable: a walk-in is "Consumidor final" (migration `sales_client_is_optional`) | Counter sales without a registered client | `a_walk_in_sale_has_no_client`, `a_walk_in_sale_without_client_is_listed_and_invoiced_as_final_consumer` |
| Low stock was a fixed threshold | `products.min_stock` (default 5): the dashboard and the products list compare `stock <= min_stock` | Each product sells at its own pace | `low_stock_follows_each_products_own_minimum`, `each_product_has_its_own_low_stock_threshold_defaulting_to_five` |

## Roles and permissions

| Original | Now |
|---|---|
| `user_account`, `app_session`, JWT | `users` and database sessions (csgt-auth) |
| `role`, `permission`, `user_role`, `role_permission` | cancerbero `roles`, `module_permissions`, `user_roles`, `role_module_permissions`; the matrix is `src/roles.rs` |
| `createRoleGuard(["admin"])`, `["admin_role", "manager_role"]`, `["employee", "admin"]`, `["admin", "employee"]` | Permissions per module, checked by the `Cancerbero` route middleware |
| PostgreSQL `GRANT`s per role | Same matrix: manager restocks and invoices, employee and cashier create sales, cashier invoices, client books |
| `/auth/register` gave the client role | `/register` is on and the `Registered` listener (`roles::give_client_role`) gives the client role inside the register transaction |

The 20 extra roles and 25 permissions of the demo data (`barber_senior`, `view_dashboard`, ...) had no checks anywhere and are not ported.

## Matrix

| Module | admin | manager | employee | cashier | client |
|---|---|---|---|---|---|
| `reports.dashboard` | all | index | | | |
| `operation.reservations` | all | read | read, create, edit, complete/cancel (`update`) | read | |
| `operation.sales` | all | read, destroy (void) | read, create | read, create | |
| `operation.invoices` (`store`) | yes | yes | | yes | |
| `inventory.products` | all | all | read | read | |
| `inventory.restock` (`store`) | yes | yes | | | |
| `inventory.categories`, `inventory.suppliers` | all | read | | | |
| `catalogs.services` | all | all | read | read | |
| `catalogs.users` | all | | read | | |
| `catalogs.roles` | all | | | | |
| `portal.reservations` | all | | | | index, create, update (own only) |

## Panel screens

| Screen | Route | Permission (handler path) |
|---|---|---|
| Categories, suppliers, products, services (csgt-crud) | `/inventory/categories`, `/inventory/suppliers`, `/inventory/products`, `/catalogs/services` | `<module>.index/data/create/store/edit/update/destroy` |
| Restock form and action | `GET`/`POST /inventory/products/{id}/restock` | `inventory.restock.store` (declared) |
| Agenda of a day | `GET /operation/reservations?date=` | `operation.reservations.index` |
| Book, reschedule | `POST /operation/reservations`, `PUT /operation/reservations/{id}` | `.store`, `.update` |
| Complete, cancel | `POST /operation/reservations/{id}/complete`, `/cancel` | `operation.reservations.update` (declared) |
| Reservation list with filters | `GET /operation/reservations/list`, `POST .../list/data` | `operation.reservations.index`, `.data` (declared) |
| Sales list, new sale, invoice view, void | `/operation/sales`, `/create`, `POST`, `/{id}`, `DELETE /{id}` | `operation.sales.index/data/create/store/detail/destroy` |
| Invoice from a reservation | `POST /operation/invoices` | `operation.invoices.store` |
| Dashboard | `GET /reports/dashboard` | `reports.dashboard.index` |

`tests/panel_*.rs` check every row above for each of the five roles (401 when the role lacks the permission, a login redirect for guests). `tests/concurrency.rs` books the same barber twice on two real connections; it found that the overlap check, a plain read after the barber's row lock, read the snapshot of the transaction's first query and let both bookings in. The check is now a locking read (`FOR UPDATE OF reservations`).

## Open

- The client portal's own-reservations rule (see above).
- The client portal's "own reservations only" rule is enforced by the B4 handlers; `portal.reservations` grants the module.
