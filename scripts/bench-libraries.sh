#!/bin/sh
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
into="${1:-$HOME/.cache/usta-bench-libraries}"
yard="$(mktemp -d "${TMPDIR:-/tmp}/usta-libraries.XXXXXX")"
trap 'rm -rf "$yard"' EXIT
mkdir -p "$into"
for task in usta-frozen usta-ended usta-points usta-slot usta-proof usta-store usta-kit usta-settings; do
  its="$root/crates/ade-bench/tasks/$task"
  cp -R "$its/repo" "$yard/$task"
  cd "$yard/$task"
  USTA="$root" USTA_BENCH_LIBRARIES="$yard/none" sh "$its/setup/setup.sh"
  CARGO_NET_OFFLINE=false cargo fetch --target "$(rustc -vV | sed -n 's/^host: //p')"
  crate="$(sed -n 's/.*cargo test --quiet -p \([a-z-]*\)".*/\1/p' "$its/task.toml")"
  CARGO_TARGET_DIR="$into/target" cargo test --offline --no-run -p "$crate"
  for own in crates/*/; do
    CARGO_TARGET_DIR="$into/target" cargo clean --offline -p "$(basename "$own")"
  done
  echo "$task: $(du -sm "$into/target" | cut -f 1) MB"
done
