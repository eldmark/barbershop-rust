# barbershop-rust

A barbershop app in [Laravel for Rust](https://laravel.com/rust/docs) with the softlogic packages: reservations, sales, inventory, roles and a client portal. It rewrites [`eldmark/db_barbershop`](https://github.com/eldmark/db_barbershop) (Bun + Elysia + React + PostgreSQL): the PostgreSQL triggers and procedures became Rust services in transactions, and JWT roles became `csgt-cancerbero`. See `PLAN.md` for the decisions, `DESIGN.md` for the look and `docs/parity.md` for where each original rule lives now.

- Server-rendered MiniJinja views that mount Vue 3 components inside `<csgt-layout>` from [`@csgt/sidebar`](https://www.npmjs.com/package/@csgt/sidebar) (Bootstrap 5.3, themed by `resources/sass/_variables.scss` and `_theme.scss`).
- MySQL 8.4.
- Developed test-first. See `AGENTS.md`.

## Roles

| Role | What it does |
|---|---|
| `admin` | Everything. |
| `manager` | Products (with restock), services, invoices, the dashboard, voiding sales; reads reservations, sales, categories and suppliers. |
| `employee` | Reservations (create, edit, complete, cancel), sales, reads products, services and users. |
| `cashier` | Sales and invoices; reads reservations, products and services. |
| `client` | The portal: their own reservations. Registration (`/register`) gives this role. |

The matrix is in `src/roles.rs`; the god user (`sl@barbershop.com.gt`) holds every permission.

## Quick start

Needs Rust, Node 24 and a MySQL 8.4 (`docker compose up -d db` starts one).

```shell
cp .env.example .env     # set DATABASE_URL (and DEMO_PASSWORD, to seed the demo users)
scripts/setup.sh         # key, migrations, god user, seeders, components, assets
cargo run                # http://localhost:8000, log in with CSGT_GOD_EMAIL and CSGT_GOD_PASSWORD from .env
npm run dev:vite         # hot reload, in another terminal
```

`scripts/setup.sh` never prints the god password: read it from `.env`. After editing `src/sections.rs` or `src/roles.rs`, run `cargo run -- db:seed`.

## Docker and deployment

```shell
docker compose up -d --build                    # the app on :8000 and MySQL
docker compose run --rm app db:seed --force     # once: modules, permissions, roles, god user
```

Set `APP_KEY` (`cargo run -- key:generate --show`), `APP_URL` (the app answers `400` to any other host name), `DB_PASSWORD` and the `CSGT_GOD_*` lines in `.env` first; keep `APP_DEBUG=false`. The container applies pending migrations when it starts and answers `/up` for health checks. Put HTTPS in front of port 8000 and set `middleware.trust_proxies(..)` in `src/app.rs` for your proxy. [ADR 0003](docs/decisions/0003-docker-image.md) explains the image.

## Testing

Tests need a MySQL database on port 33081 (the concurrency test also creates a `barbershop_concurrency` database next to it and empties its tables when done):

```shell
docker run -d --name barbershop-mysql -e MYSQL_ROOT_PASSWORD=password -e MYSQL_DATABASE=laravel -p 33081:3306 mysql:8.4
echo 'DATABASE_URL=mysql://root:password@127.0.0.1:33081/laravel' > .env.testing
cargo test        # business rules, roles, login and menu
npm test          # the page compiles under Vue, and the published components compile
```

## License

MIT. Based on the [Laravel for Rust skeleton](https://github.com/laravel/rust); see `LICENSE.md`.
