#!/usr/bin/env bash
# Serve the web UI and expose it on a public https URL.
#
# First choice is a Cloudflare quick tunnel. This VM blocks the tunnel port
# 7844, so cloudflared never connects here. The fallback is an srv.us SSH
# tunnel, which runs over port 22 and has no time limit.
set -euo pipefail
cd "$(dirname "$0")/.."
workspace="$(cd .. && pwd)"
port="${PORT:-3000}"

export ANIWORLD_DOWNLOAD_PATH="${ANIWORLD_DOWNLOAD_PATH:-$workspace/Downloads}"
export ANIWORLD_FFMPEG="${ANIWORLD_FFMPEG:-$HOME/bin/ffmpeg}"
export ANIWORLD_NAMING_TEMPLATE="${ANIWORLD_NAMING_TEMPLATE:-{title} ({year}) [imdbid-{imdbid}]/Season {season}/{title} S{season}E{episode}.mp4}"
export ANIWORLD_WEB_STATE="${ANIWORLD_WEB_STATE:-$workspace/web.json}"
mkdir -p "$ANIWORLD_DOWNLOAD_PATH"

if [ ! -x target/release/aniworld-rs ]; then
  export PATH="$HOME/.cargo/bin:$PATH"
  cargo build --release
fi

if ! curl -sf -m 3 "http://127.0.0.1:$port/api/health" >/dev/null; then
  setsid nohup ./target/release/aniworld-rs web --host 0.0.0.0 --port "$port" \
    > /tmp/aniworld-web.log 2>&1 < /dev/null &
  sleep 3
fi

url=""

if [ ! -x /tmp/cloudflared ]; then
  curl -sL -o /tmp/cloudflared \
    https://github.com/cloudflare/cloudflared/releases/latest/download/cloudflared-linux-amd64 2>/dev/null || true
  chmod +x /tmp/cloudflared 2>/dev/null || true
fi

if [ -x /tmp/cloudflared ]; then
  setsid nohup /tmp/cloudflared tunnel --url "http://127.0.0.1:$port" --no-autoupdate \
    > /tmp/tunnel.log 2>&1 < /dev/null &
  cloudflared_pid=$!
  for _ in $(seq 1 15); do
    url=$(grep -o -E 'https://[a-z0-9-]+\.trycloudflare\.com' /tmp/tunnel.log | head -1 || true)
    [ -n "$url" ] && curl -sf -m 5 "$url/api/health" >/dev/null && break
    url=""
    sleep 1
  done
  if [ -z "$url" ]; then
    kill "$cloudflared_pid" 2>/dev/null || true
    echo "cloudflared cannot reach its edge here; trying an srv.us tunnel." >&2
  fi
fi

if [ -z "$url" ]; then
  mkdir -p "$HOME/.ssh"
  [ -f "$HOME/.ssh/id_ed25519" ] || ssh-keygen -t ed25519 -N "" -f "$HOME/.ssh/id_ed25519" -q
  setsid nohup ssh -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null \
    -o ServerAliveInterval=30 -o ExitOnForwardFailure=yes \
    -R 1:"127.0.0.1:$port" srv.us > /tmp/srvus.log 2>&1 < /dev/null &
  for _ in $(seq 1 30); do
    url=$(grep -o -E 'https://[a-z0-9]+\.srv\.us' /tmp/srvus.log | tail -1 || true)
    [ -n "$url" ] && break
    sleep 1
  done
fi

if [ -z "$url" ]; then
  echo "No public URL. Check /tmp/tunnel.log and /tmp/srvus.log." >&2
  exit 1
fi

echo "$url"
