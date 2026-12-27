#!/bin/sh
set -u
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root" || exit 1
hits="$(rg -n --glob '*.rs' '^\s*(//|/\*)' crates || true)"
if [ -n "$hits" ]; then
  echo "comments in Rust are forbidden; rename, type or test instead:" >&2
  echo "$hits" >&2
  exit 1
fi
