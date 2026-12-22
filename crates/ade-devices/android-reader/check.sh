#!/bin/sh
set -eu
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
cp -R "$here/src" "$here/build.sh" "$work"
"$work/build.sh" > "$work/said" 2>&1 || { cat "$work/said" >&2; exit 1; }
if cmp -s "$work/reader.dex" "$here/reader.dex" && cmp -s "$work/SHA256SUMS" "$here/SHA256SUMS"; then
  echo "reader.dex is what its source gives"
else
  echo "reader.dex is not what its source gives: run build.sh and look at what changed" >&2
  exit 1
fi
