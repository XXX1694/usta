#!/bin/sh
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
remote="$root/scripts/played/remote.py"
build="cargo build -p ade-ui --features driver"
builds="$(python3 "$remote" --builds "$@")" || exit $?
if [ "$builds" = yes ]; then
  cargo="$(command -v cargo || echo "$HOME/.cargo/bin/cargo")"
  (cd "$root" && "$cargo" ${build#cargo } >&2) || {
    echo "play: Usta did not build: $build" >&2
    exit 2
  }
fi
exec python3 "$remote" "$@"
