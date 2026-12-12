#!/usr/bin/env bash
# Keep the web server and the public tunnel up.
#
# The srv.us public name comes from the SSH key, so the link stays the same
# after a reconnect. Run this in the background and the link survives a
# dropped SSH channel.
set -u
cd "$(dirname "$0")/.."
workspace="$(cd .. && pwd)"
port="${PORT:-3000}"
log=/tmp/srvus.log

export ANIWORLD_DOWNLOAD_PATH="${ANIWORLD_DOWNLOAD_PATH:-$workspace/Downloads}"
export ANIWORLD_FFMPEG="${ANIWORLD_FFMPEG:-$HOME/bin/ffmpeg}"
export ANIWORLD_NAMING_TEMPLATE="${ANIWORLD_NAMING_TEMPLATE:-{title} ({year}) [imdbid-{imdbid}]/Season {season}/{title} S{season}E{episode}.mp4}"
export ANIWORLD_WEB_STATE="${ANIWORLD_WEB_STATE:-$workspace/web.json}"
mkdir -p "$ANIWORLD_DOWNLOAD_PATH" "$HOME/.ssh"
[ -f "$HOME/.ssh/id_ed25519" ] || ssh-keygen -t ed25519 -N "" -f "$HOME/.ssh/id_ed25519" -q

while true; do
  if ! curl -sf -m 3 "http://127.0.0.1:$port/api/health" >/dev/null; then
    setsid nohup ./target/release/aniworld-rs web --host 0.0.0.0 --port "$port" \
      >> /tmp/aniworld-web.log 2>&1 < /dev/null &
    sleep 3
  fi

  ssh -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null \
    -o ServerAliveInterval=15 -o ServerAliveCountMax=2 -o ExitOnForwardFailure=yes \
    -R 1:"127.0.0.1:$port" srv.us >> "$log" 2>&1

  echo "$(date -u +%H:%M:%S) tunnel dropped, reconnect in 5s" >> "$log"
  sleep 5
done
