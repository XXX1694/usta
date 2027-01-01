#!/bin/sh
set -u
cd "$(dirname "$0")/.." || exit 2
walk=scripts/played/walk.py
case " $* " in *" -h "* | *" --help "*) exec python3 "$walk" finish --help ;; esac
out="$(python3 "$walk" plan "$@")" || exit $?
cargo="$(command -v cargo || echo "$HOME/.cargo/bin/cargo")"
while read -r log words; do
  echo "map-walk: cargo $(echo "$words" | cut -c 1-96)" >&2
  "$cargo" $words > "$out/$log" 2>&1 < /dev/null
  echo "exit $?" >> "$out/$log"
done < "$out/cargo.txt"
exec python3 "$walk" finish "$@"
