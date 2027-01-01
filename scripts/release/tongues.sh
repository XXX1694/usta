#!/bin/sh
set -eu
tag="${1:?usage: tongues.sh <tag>}"
version="$(echo "$tag" | sed 's/^v\(.*\)-beta\..*$/\1/')"
folds="$(sh "$(dirname "$0")/whats-new.sh" "$version" tongues)"
[ -n "$folds" ] || exit 0
page="$(gh release view "$tag" --json body --jq .body)"
case "$page" in
  *"<details><summary>"*)
    echo "the page of $tag has its other tongues already"
    exit 0
    ;;
esac
room="$(mktemp -d "${TMPDIR:-/tmp}/usta-tongues.XXXXXX")"
trap 'rm -rf "$room"' EXIT
printf '%s\n\n%s\n' "$page" "$folds" > "$room/page.md"
gh release edit "$tag" --notes-file "$room/page.md"
