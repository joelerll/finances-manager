#!/bin/sh
set -eu

cd "$(dirname "$0")/.."
export PATH="${CARGO_INSTALL_ROOT:-${CARGO_HOME:-$HOME/.cargo}}/bin:$PATH"
if ! command -v cargo-watch >/dev/null 2>&1; then
    if ! cargo install cargo-watch --locked; then
        echo 'No se pudo instalar cargo-watch. Se iniciará el servidor sin reinicio automático.' >&2
        exec cargo run -- web
    fi
fi
exec cargo watch -w src -w web -w Cargo.toml -w Cargo.lock -x 'run -- web'
