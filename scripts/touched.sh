#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
branch="${1:?usage: touched.sh <branch>}"
whole='[{"part":"lint","run":"lint"},{"part":"crates","run":"crates"},{"part":"window","run":"window"}]'
if [ "$branch" = beta ] && other="$(git rev-parse -q --verify 'HEAD^2')" &&
  [ "$(git rev-parse 'HEAD^{tree}')" = "$(git rev-parse "$other^{tree}")" ] &&
  [ -n "$(./scripts/green.sh "$other")" ]; then
  echo "crates="
  echo "warm=1"
  echo "parts=$whole"
  exit 0
fi
case "$branch $(git log -1 --format=%s)" in
  "super/"*" compile: "*) echo "crates="; echo 'parts=[]'; exit 0 ;;
esac
case "$branch" in
  beta | v* | super/release-*) echo "parts=$whole"; exit 0 ;;
esac

base=""
fewest=""
for ref in origin/beta $(git for-each-ref --format='%(refname:short)' 'refs/remotes/origin/super/release-*'); do
  since="$(git merge-base "$ref" HEAD 2>/dev/null)" || continue
  count="$(git rev-list --count "$since..HEAD")"
  if [ -z "$fewest" ] || [ "$count" -lt "$fewest" ]; then base="$since"; fewest="$count"; fi
done
[ -n "$base" ] || { echo "parts=$whole"; exit 0; }
changed="$(git diff --name-only "$base" HEAD)"
if echo "$changed" | grep -qE '^(\.github/workflows/(check|compile)\.yml|scripts/(check|touched|run-tests|window-linux)\.sh|scripts/(only-on-the-mac|window-only-on-the-mac)\.txt)$'; then
  echo "parts=$whole"
  exit 0
fi
of_the_mac='ade-files|ade-host|ade-release|ade-devices'
touched="$(echo "$changed" | sed -n 's|^crates/\([a-z-]*\)/.*|\1|p' | sort -u)"
if echo "$changed" | grep -qE '^(Cargo\.(toml|lock)|scripts/check\.sh)$'; then
  touched="$(ls crates)"
fi
more=yes
while [ -n "$more" ]; do
  more=""
  for file in crates/*/Cargo.toml; do
    name="$(basename "$(dirname "$file")")"
    if echo "$touched" | grep -qx "$name"; then continue; fi
    for known in $touched; do
      if grep -qE "^$known( |\.|=)" "$file"; then
        touched="$(printf '%s\n%s' "$touched" "$name")"
        more=yes
        break
      fi
    done
  done
done
read_by_core='^(crates/|scripts/|docs/|\.claude/skills/verify-usta/|\.github/workflows/map\.yml$|README[^/]*\.md$|CLAUDE\.md$)'
if echo "$changed" | grep -qE "$read_by_core" && ! echo "$touched" | grep -qx ade-core; then
  touched="$(printf '%s\nade-core' "$touched")"
fi
crates="$(echo "$touched" | grep -v '^$' | grep -vxE 'ade-ui|ade-words|ade-draw' | sort | tr '\n' ' ' | sed 's/ $//' || true)"
only() { echo "$crates" | tr ' ' '\n' | grep "$@" | tr '\n' ' ' | sed 's/ $//' || true; }
mac="$(only -xE "$of_the_mac")"
echo "linux=$(only -vxE "$of_the_mac")"
parts=""
case "$branch" in
  super/*) echo "window=linux" ;;
  *) parts='{"part":"window","run":"window"}' ;;
esac
[ -z "$mac" ] || parts="${parts:+$parts,}{\"part\":\"crates\",\"run\":\"crates\"}"
echo "crates=$mac"
echo "parts=[$parts]"
