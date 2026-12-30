#!/bin/sh
set -eu
tag="${1:?usage: version.sh <tag>}"
case "$tag" in
  v*) ;;
  *) echo "the tag must begin with v" >&2; exit 1 ;;
esac
room="$(mktemp -d)"
trap 'rm -rf "$room"' EXIT
file="$room/${tag}.txt"
printf 'Usta %s. GitHub counts how often this file is downloaded; that is how many signed Ustas of this version have been counted.\n' "$tag" > "$file"
if ! gh release view usage > /dev/null 2>&1; then
  echo "there is no release named usage yet; skip ${tag}.txt" >&2
  exit 0
fi
if gh release view usage --json assets --jq '.assets[].name' | grep -qx "${tag}.txt"; then
  echo "${tag}.txt is already on the usage release"
  exit 0
fi
gh release upload usage "$file"
echo "uploaded ${tag}.txt to the usage release"
