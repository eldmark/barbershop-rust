#!/usr/bin/env bash
# Sets up a new project: .env, key, migrations, god user, seeders, published components, assets.
# Safe to run again: nothing is replaced. It never prints CSGT_GOD_PASSWORD; read it from .env.
set -euo pipefail
cd "$(dirname "$0")/.."

app() { cargo run --quiet -- "$@"; }

[ -f .env ] || cp .env.example .env
grep -q '^APP_KEY=.\+' .env || app key:generate

app migrate --force
app csgt:god --init                 # writes CSGT_GOD_* into .env unless the password is already there
app db:seed --force                 # sections, modules, permissions, menus, then the god user
app crud:publish
app admin:publish

if [ -f package.json ]; then
    npm install
    npm run build
fi

echo "Done. Start the app with: cargo run   (god login: see CSGT_GOD_EMAIL in .env)"
