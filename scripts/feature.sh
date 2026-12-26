#!/bin/zsh
set -u
cd "$(dirname "$0")/.." || exit 1
map=.claude/skills/verify-usta/references/features
want="${1:?usage: feature.sh <name or number from the feature map> [<ade-ui with driver>] [<folder>]}"
names=($(sed -n 's/^- \[\([a-z-]*\)\].*/\1/p' $map/README.md))
if [[ "$want" == <-> ]]; then name="${names[$want]:-}"; else name="$want"; fi
if [ -z "$name" ] || [ ! -f "$map/$name.md" ]; then
  print -u2 "no feature '$want': the map has ${#names}, named in $map/README.md"
  exit 2
fi
steps="scripts/shots/map/$name.txt"
if [ ! -f "$steps" ]; then
  print -u2 "no scenario for '$name'"
  grep '^No picture: ' "$map/$name.md" >&2
  exit 1
fi
usta="${2:-target/debug/ade-ui}"
if [ ! -x "$usta" ]; then
  print -u2 "no program at $usta: cargo build -p ade-ui --features driver"
  exit 2
fi
PLAY="$steps" ./scripts/shots.sh "$usta" "${3:-target/shots}"
