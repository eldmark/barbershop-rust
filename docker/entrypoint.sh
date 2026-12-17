#!/bin/sh
# Applies pending migrations, then starts the server (or runs the command given to the container).
set -e

if [ "$#" -eq 0 ]; then
    ./barbershop migrate --force
    exec ./barbershop
fi

exec ./barbershop "$@"
