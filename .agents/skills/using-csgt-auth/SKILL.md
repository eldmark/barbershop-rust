---
name: using-csgt-auth
description: How to use csgt-auth in a Laravel for Rust application. Login, registration, password reset, email verification and password confirmation screens for CSGT apps. Load it before writing code that touches this package.
---

# Using csgt-auth

Login, registration, password reset, email verification and password confirmation screens for CSGT apps.

## Install

```toml
[dependencies]
csgt-auth = { git = "https://github.com/softlogic-gt/ui-rust", tag = "v0.3.0" }
```

## What the app adds

```rust
.with_providers(|p| { p.add(csgt_auth::AuthServiceProvider::<User>::new() /* .with_verification() */); })
.with_auth(|auth, config| {
    auth.session::<model::Users<User>>();
    csgt_auth::pages(auth, config);
    // csgt_auth::verification_pages::<User>(auth); // only when User derives MustVerifyEmail
})
// impl From<&User> for Address
```

- A package cannot register the guard: `with_auth` is the app's.
- `users` needs `active` (default true) unless `AUTH_REQUIRE_ACTIVE=false`; an inactive user gets the wrong-password response.
- A layout (`AUTH_LAYOUT`, default `layouts.app`) with a `content` block that loads `@csgt/sidebar`.
- Routes are PHP's: `/login`, `/logout`, `/register`, `/password/{reset,email,confirm}`, `/email/{verify,resend}`. `AUTH_HOME` (`/home`) is where success goes.
- Screens get props as one JSON attribute, so `{{` in old input is safe. Do not print `old` values another way.
- Env: `AUTH_REGISTER`, `AUTH_RESET`, `AUTH_CONFIRM`, `AUTH_MAX_ATTEMPTS`, `AUTH_DECAY_MINUTES`, `AUTH_LOCALE` (`en`/`es`), `AUTH_TAGLINE`.
- Full guide: `docs/usage.md`.

## Coming from PHP

[`docs/parity.md`](../../../docs/parity.md) maps each `csgt/ui` call to its Rust equivalent.
