#!/bin/sh
set -eu
commit="${1:-798ee1d}"
into="${2:?usage: bench-before.sh <commit> <file to write the program to>}"
root="$(cd "$(dirname "$0")/.." && pwd)"
yard="$(mktemp -d "${TMPDIR:-/tmp}/usta-before.XXXXXX")"
trap 'rm -rf "$yard"' EXIT
git -C "$root" archive "$commit" | tar -x -C "$yard"
cp -R "$root/crates/ade-bench" "$yard/crates/"
git -C "$root" show "$commit:Cargo.toml" | sed 's|^members = \[|members = [ "crates/ade-bench",|' > "$yard/Cargo.toml"
cp "$root/Cargo.lock" "$yard/Cargo.lock"
(cd "$yard" && CARGO_TARGET_DIR="$yard/target" cargo build -p ade-bench)
mkdir -p "$(dirname "$into")"
cp "$yard/target/debug/ade-bench" "$into"
echo "$into is the harness of $commit"
