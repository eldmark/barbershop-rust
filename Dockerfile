# syntax=docker/dockerfile:1

# 1. Frontend assets
FROM node:24-slim AS assets
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY vite.config.js ./
COPY resources resources
COPY public public
RUN npm run build

# 2. The release binary
FROM rust:1-bookworm AS build
WORKDIR /app
# The csgt packages are git dependencies.
ENV CARGO_NET_GIT_FETCH_WITH_CLI=true
COPY . .
RUN cargo build --release --locked 2>/dev/null || cargo build --release

# 3. Runtime: the binary and what it reads while it runs (docs: Deployment, "What goes on the server")
FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --uid 10001 app
WORKDIR /app
COPY --from=build /app/target/release/barbershop ./barbershop
COPY --from=build /app/resources/views resources/views
COPY --from=assets /app/public public
COPY --chown=app:app storage storage
COPY docker/entrypoint.sh /entrypoint.sh
RUN chown -R app:app /app
USER app

ENV APP_ENV=production APP_DEBUG=false SERVER_HOST=0.0.0.0 SERVER_PORT=8000
EXPOSE 8000
HEALTHCHECK --interval=10s --timeout=3s --start-period=20s --retries=5 \
    CMD curl -fsS http://127.0.0.1:8000/up || exit 1
ENTRYPOINT ["/entrypoint.sh"]
