#!/usr/bin/env bash
# Build once, then serve the web UI on all interfaces so a phone on the
# same network (or a forwarded port) can open it.
set -euo pipefail
cd "$(dirname "$0")/.."
port="${PORT:-8080}"

if [ ! -x target/release/aniworld-rs ]; then
  cargo build --release
fi

exec ./target/release/aniworld-rs web --host 0.0.0.0 --port "$port"
