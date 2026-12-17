# 0003. A three-stage image, migrations at start

- Status: accepted
- Date: 2026-12-17

## Context

The deployment guide of Laravel for Rust says what a server needs next to the binary: `public/`, `resources/views/` and `storage/`.

## Decision

- Stage 1 builds the assets (`node:24-slim`), stage 2 the release binary (`rust:1-bookworm`, with git for the package dependencies), stage 3 is `debian:bookworm-slim` with `ca-certificates` and `curl` only, running as a non-root user.
- `docker/entrypoint.sh` runs `migrate --force` and then the server; any other command (`db:seed --force`, `csgt:god --rotate`) is passed to the binary. Seeding is a deliberate step, not automatic.
- `HEALTHCHECK` and the compose healthcheck call `/up`. `compose.yaml` runs the app with MySQL 8.4 and reads `.env`; the same file serves a laptop and a single server (behind HTTPS).
- `CSGT_GOD_PASSWORD` comes from the environment or `.env`, which `.dockerignore` keeps out of the image.

## Consequences

- Several instances applying migrations at once is not handled; run migrations from one place when scaling out.
- The runtime image has no shell tools beyond Debian's; use `docker compose run --rm app <command>` for the app's commands.
