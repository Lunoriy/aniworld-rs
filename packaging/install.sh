#!/bin/sh
# Install aniworld and aniworld-w into $PREFIX/bin (default: /usr/local).
#   ./install.sh
#   sudo ./install.sh
#   sudo PREFIX=/usr ./install.sh
set -eu

here=$(cd "$(dirname "$0")" && pwd)
prefix=${PREFIX:-/usr/local}

install -Dm755 "$here/aniworld" "$prefix/bin/aniworld"
install -Dm755 "$here/aniworld-w" "$prefix/bin/aniworld-w"

printf 'installed: %s/bin/aniworld, %s/bin/aniworld-w\n' "$prefix" "$prefix"
printf 'try: aniworld --version && aniworld-w\n'
