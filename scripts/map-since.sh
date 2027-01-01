#!/bin/sh
set -eu
asked="${1:-}"
if [ -n "$asked" ]; then
  echo "since=$asked"
  exit 0
fi
here="$(git rev-parse HEAD)"
last="$(gh run list --workflow map --branch beta --status success --limit 1 --json headSha --jq '.[0].headSha // ""')"
if [ "$last" = "$here" ]; then
  echo "since="
elif [ -n "$last" ] && git merge-base --is-ancestor "$last" HEAD 2> /dev/null; then
  echo "since=$last"
else
  echo "since=all"
fi
