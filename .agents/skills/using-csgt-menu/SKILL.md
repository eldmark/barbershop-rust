---
name: using-csgt-menu
description: How to use csgt-menu in a Laravel for Rust application. Builds the CSGT sidebar menu from a flat list of menu items. Load it before writing code that touches this package.
---

# Using csgt-menu

Builds the CSGT sidebar menu from a flat list of menu items.

## Install

```toml
[dependencies]
csgt-menu = { git = "https://github.com/softlogic-gt/menu-rust", tag = "v0.3.0" }
```

## API

```rust
use csgt_menu::{MenuItem, render_html, nodes};

// Flat list. The first item decides the shape: by_id (id/parent_id) or by_route (route/parent_route).
let items = vec![
    MenuItem::by_route("catalogs", None, "Catalogs", true),
    MenuItem::by_route("catalogs.users.index", Some("catalogs".into()), "Users", false).icon("fa fa-users"),
];

// Sidebar HTML. `selected` is the active leaf's route; closures resolve URL and label.
let html = render_html(&items, Some("catalogs.users.index"), |route, params| router.url(route, params), |name| t(name))?;

// JSON tree for <csgt-layout :menu>: [{label, icon, url, active, children}] (routes shape only).
let tree = nodes(&items, Some("catalogs.users.index"), |route| router.url(route), |name| t(name))?;
```

- Ids shape: `MenuItem::by_id(id, parent_id, name).route(r).icon(i).params([(k, v)])`; roots have `parent_id` 0; branches have no route.
- Routes shape: `has_children` is trusted, not derived.
- Labels and icons are HTML-escaped (unlike PHP). A leaf without a route returns `MenuError::MissingRoute`; a parent cycle (duplicate id/route in an ancestor chain) returns `MenuError::Cycle`. Both functions return `Result`.
- Full guide: `docs/usage.md`.

## Coming from PHP

[`docs/parity.md`](../../../docs/parity.md) maps each `csgt/menu` call to its Rust equivalent.
