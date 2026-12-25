#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
branch="${1:?usage: touched.sh <branch>}"
whole='[{"part":"lint","run":"lint"},{"part":"crates","run":"crates"},{"part":"window","run":"window"}]'
if [ "$branch" = beta ] && other="$(git rev-parse -q --verify 'HEAD^2')" &&
  [ "$(git rev-parse 'HEAD^{tree}')" = "$(git rev-parse "$other^{tree}")" ] &&
  [ -n "$(gh run list --workflow check --commit "$other" --status success --limit 1 --json databaseId --jq '.[].databaseId')" ]; then
  echo "crates="
  echo "warm=1"
  echo "parts=$whole"
  exit 0
fi
case "$branch" in
  beta | v* | super/release-*) echo "parts=$whole"; exit 0 ;;
esac

case "$(git log -1 --format=%s)" in
  "compile: "*) echo "crates="; echo 'parts=[{"part":"window","run":"compile"}]'; exit 0 ;;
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
if echo "$changed" | grep -qE '^(Cargo\.(toml|lock)|scripts/check\.sh)$'; then
  echo "crates="
  echo 'parts=[{"part":"window","run":"lint window"},{"part":"crates","run":"crates"}]'
  exit 0
fi

touched="$(echo "$changed" | sed -n 's|^crates/\([a-z-]*\)/.*|\1|p' | sort -u)"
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
crates="$(echo "$touched" | grep -v '^$' | grep -vxE 'ade-ui|ade-words|ade-draw' | sort | tr '\n' ' ' | sed 's/ $//' || true)"
parts='{"part":"window","run":"lint window"}'
[ -z "$crates" ] || parts="$parts,{\"part\":\"crates\",\"run\":\"crates\"}"
echo "crates=$crates"
echo "parts=[$parts]"
