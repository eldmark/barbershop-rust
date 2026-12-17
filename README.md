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
cp .env.example .env     # set DATABASE_URL and DEMO_PASSWORD (seeds the demo users)
scripts/setup.sh         # key, migrations, god user, seeders, components, assets
cargo run                # http://localhost:8000
npm run dev:vite         # hot reload, in another terminal
```

- `/` is the public client portal (services board, three-step booking, "my reservations"); `/register` creates a client.
- `/login` with a demo user (`admin@example.com`, `manager@example.com`, `employee@example.com`, `cashier@example.com`, `client@example.com`, all with `DEMO_PASSWORD`) or with the god user (`CSGT_GOD_EMAIL`; its password is in `.env` and is never printed). Staff land on `/home`, the panel; clients land on their reservations.
- `scripts/setup.sh` is safe to run again. After editing `src/sections.rs` or `src/roles.rs`, run `cargo run -- db:seed`.

### Configuration

| Variable | Default | Meaning |
|---|---|---|
| `DEMO_PASSWORD` | empty | Password of every demo user. Empty seeds no demo data; leave it empty in production. |
| `SHOP_OPEN`, `SHOP_CLOSE` | `09:00`, `19:00` | Opening hours: the slots the portal offers. |
| `SHOP_DAYS` | `1,2,3,4,5,6` | Open days, ISO weekdays (1 is Monday, 7 is Sunday). |
| `SHOP_SLOT_MINUTES` | `30` | Length of a slot. |
| `SHOP_DAYS_AHEAD` | `30` | How far ahead a client can book. |
| `SHOP_TIMEZONE` | `America/Guatemala` | Timezone of the shop's clock. |

## Docker and deployment

```shell
docker compose up -d --build                    # the app on :8000 and MySQL
docker compose run --rm app db:seed --force     # once: modules, permissions, roles, god user
```

Set `APP_KEY` (`cargo run -- key:generate --show`), `APP_URL` (the app answers `400` to any other host name), `DB_PASSWORD` and the `CSGT_GOD_*` lines in `.env` first; keep `APP_DEBUG=false`. The container applies pending migrations when it starts and answers `/up` for health checks. Put HTTPS in front of port 8000 and set `middleware.trust_proxies(..)` in `src/app.rs` for your proxy. [ADR 0003](docs/decisions/0003-docker-image.md) explains the image.

## Testing

Tests need a MySQL database (port 33081 here; any `DATABASE_URL` works) (the concurrency test also creates a `barbershop_concurrency` database next to it and empties its tables when done):

```shell
docker run -d --name barbershop-mysql -e MYSQL_ROOT_PASSWORD=password -e MYSQL_DATABASE=laravel -p 33081:3306 mysql:8.4
echo 'DATABASE_URL=mysql://root:password@127.0.0.1:33081/laravel' > .env.testing
cargo test        # business rules, roles, portal, panel and the end-to-end flows (tests/flows.rs)
npm test          # Vue components (panel, portal, Spanish texts) and the rendered pages compile
```

CI (`.github/workflows/ci.yml`) runs `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test` against a MySQL service, `npm test`, `npm run build` and `docker build`.

## License

MIT. Based on the [Laravel for Rust skeleton](https://github.com/laravel/rust); see `LICENSE.md`.
