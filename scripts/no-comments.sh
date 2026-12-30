#!/bin/sh
set -u
here="$(dirname "$0")" || exit 1
root="$(cd "$here/.." && pwd)" || exit 1
cd "$root" || exit 1

command -v find >/dev/null 2>&1 || {
  echo "no-comments: find is required" >&2
  exit 1
}
command -v grep >/dev/null 2>&1 || {
  echo "no-comments: grep is required" >&2
  exit 1
}
command -v sed >/dev/null 2>&1 || {
  echo "no-comments: sed is required" >&2
  exit 1
}
command -v mktemp >/dev/null 2>&1 || {
  echo "no-comments: mktemp is required" >&2
  exit 1
}

list="$(mktemp)" || exit 1
hits="$(mktemp)" || {
  rm -f "$list"
  exit 1
}
trap 'rm -f "$list" "$hits"' EXIT

if ! find crates -type f -name '*.rs' > "$list"; then
  echo "no-comments: find failed under crates" >&2
  exit 1
fi
if [ ! -s "$list" ]; then
  echo "no-comments: no .rs files under crates" >&2
  exit 1
fi

found=0
while IFS= read -r file; do
  if [ ! -f "$file" ]; then
    echo "no-comments: missing $file" >&2
    exit 1
  fi
  set +e
  lines="$(grep -nE '^[[:space:]]*(//|/\*)' "$file" 2>&1)"
  code=$?
  set -e
  if [ "$code" -ge 2 ]; then
    echo "no-comments: grep failed on $file:" >&2
    printf '%s\n' "$lines" >&2
    exit 1
  fi
  if [ "$code" -eq 0 ]; then
    found=1
    printf '%s\n' "$lines" | sed "s|^|$file:|" >> "$hits"
  fi
done < "$list"

if [ "$found" -ne 0 ]; then
  echo "comments in Rust are forbidden; rename, type or test instead:" >&2
  cat "$hits" >&2
  exit 1
fi
