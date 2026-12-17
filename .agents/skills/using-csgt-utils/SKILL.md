---
name: using-csgt-utils
description: How to use csgt-utils in a Laravel for Rust application. Spanish number spell-out, date conversions, the Banguat exchange rate and the users, roles and profile screens for CSGT apps. Load it before writing code that touches this package.
---

# Using csgt-utils

Spanish number spell-out, date conversions and the Banguat exchange rate for CSGT apps.

## Install

```toml
[dependencies]
csgt-utils = { git = "https://github.com/softlogic-gt/utils-rust", tag = "v0.3.0" }
```

## API

```rust
use csgt_utils::{Currency, SpellOutOptions, spell_out, human_to_mysql_date, mysql_to_human_date};

// Spanish spell-out. Amount is a string: [-]digits, optional decimals after `separator`.
let options = SpellOutOptions { currency: Some(Currency::Q), ..Default::default() }; // decimals 2, ".", "con"
spell_out("150.75", &options)?; // "ciento cincuenta QUETZALES con setenta y cinco"

// Dates. None where PHP returned '0000-00-00 00:00' / '00-00-0000 00:00'.
human_to_mysql_date("25/12/2023 08:30", "/"); // Some("2023-12-25 08:30")
mysql_to_human_date("2023-12-25", "/");        // Some("25/12/2023")

// Feature `banguat`: 0.0 on any failure, never an error (management contract).
let rate: f64 = csgt_utils::exchange_rate().await;
```

- `Currency` is `Q`, `Gtq` or `UsDollar`; `"US$".parse::<Currency>()` gives `UnknownCurrency` for other codes.
- `spell_out` errors: `InvalidAmount` (exponents, spaces, text), `TooLarge` (over 18 digits). Spanish only; `uno` is `un` only for a whole integer part of 1.
- Output never contains ICU's soft hyphen (U+00AD) that PHP prints in `seis-`..`nove-cientos` before `mil`/`millones`.
- Dates and times that do not exist (`31/02/2023`, `24:00`) are `None`; PHP rolled them over.
- Full guide: `docs/usage.md`.

## Admin screens (feature `admin`)

Users, roles and profile for apps with csgt-cancerbero and csgt-crud. The app registers `csgt_cancerbero::CancerberoServiceProvider`, `csgt_crud::CrudServiceProvider` and `csgt_utils::admin::AdminServiceProvider`, calls `csgt_utils::admin::routes::<User>(route)` inside `routing.web(..)`, runs `laravel admin:publish` and registers `admin-users-edit`, `admin-roles-edit` and `admin-profile` (plus csgt-crud's `crud-index`) in `resources/js/app.js`.

- Permissions are `catalogs.users.*` and `catalogs.roles.*` (index, data, create, store, edit, detail, update, destroy); the profile needs only a login. Seed those modules with cancerbero `Section`s.
- The god role and the users holding it are invisible to everyone else; only god assigns it. You cannot deactivate, delete or demote yourself. A role with users cannot be deleted. Saving discards the cached menus.
- Pages print no record value: Vue loads `.../{id}/detail` as JSON, so `{{ }}` in a name round-trips. Keep it that way in any form you add.
- Texts are Spanish; the layout is `ADMIN_LAYOUT` (default `layouts.app`).

## Coming from PHP

[`docs/parity.md`](../../../docs/parity.md) maps each `csgt/utils` call to its Rust equivalent.
