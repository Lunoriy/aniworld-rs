#!/usr/bin/env bash
# Serve the web UI and expose it through a free Cloudflare quick tunnel.
# The codespace port shows a GitHub sign-in page to visitors, the tunnel does not.
set -euo pipefail
cd "$(dirname "$0")/.."
port="${PORT:-8080}"

if [ ! -x target/release/aniworld-rs ]; then
  cargo build --release
fi

if ! curl -sf -m 3 "http://127.0.0.1:$port/api/health" >/dev/null; then
  setsid nohup ./target/release/aniworld-rs web --host 0.0.0.0 --port "$port" \
    > /tmp/aniworld-web.log 2>&1 < /dev/null &
  sleep 3
fi

if [ ! -x /tmp/cloudflared ]; then
  curl -sL -o /tmp/cloudflared \
    https://github.com/cloudflare/cloudflared/releases/latest/download/cloudflared-linux-amd64
  chmod +x /tmp/cloudflared
fi

setsid nohup /tmp/cloudflared tunnel --url "http://127.0.0.1:$port" --no-autoupdate \
  > /tmp/tunnel.log 2>&1 < /dev/null &
sleep 10
grep -o -E 'https://[a-z0-9-]+\.trycloudflare\.com' /tmp/tunnel.log | head -1
