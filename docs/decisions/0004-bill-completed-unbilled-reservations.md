# 0004. Bill completed reservations that have no sale

- Status: accepted
- Date: 2026-12-17

## Context

The original only billed `pending` reservations, and billing completed them. A reservation completed from the agenda
without billing could never be billed afterwards. The owner approved changing this.

## Decision

`sales::invoice_reservation` runs in one transaction and locks the reservation row with `FOR UPDATE`:

- `pending`: billed and completed, as before.
- `completed` with no non-voided sale: billed, stays `completed`.
- `completed` with a live sale: `AlreadyBilled` (409). A voided (soft-deleted) sale does not count, so the
  reservation is billable again.
- `cancelled`: `InvalidTransition` (409), never billable.

The agenda read model exposes `billable`; the panel shows "Facturar" for completed-unbilled reservations to the roles
that already hold `operation.invoices.store` (cashier, manager, admin).

## Consequences

Closing a reservation without billing is no longer a dead end. This differs on purpose from the PostgreSQL original
(`docs/parity.md`). The row lock makes two concurrent bills take turns, so the second sees the first sale; the
`tests/concurrency_billing.rs` test races them on two real connections.
