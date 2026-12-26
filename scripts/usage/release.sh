#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
tag=usage
room="$(mktemp -d)"
if gh release view "$tag" > /dev/null 2>&1; then
  echo "the release $tag is there already"
  exit 0
fi
say() { echo "Usta downloads this file $2. GitHub counts the downloads, and $3." > "$room/$1.txt"; }
say day "once on a day it is used" "that is how many people use Usta in a day"
say week "once in a week it is used" "that is how many people use Usta in a week"
say month "once in a month it is used" "that is how many people use Usta in a month"
say first "once, on the first day it is counted" "that is how many Ustas there have been"
git fetch --quiet --no-tags origin "+refs/heads/beta:refs/remotes/origin/beta"
oldest="$(git rev-list --max-parents=0 refs/remotes/origin/beta | tail -n 1)"
gh release create "$tag" "$room/day.txt" "$room/week.txt" "$room/month.txt" "$room/first.txt" \
  --target "$oldest" --prerelease --latest=false \
  --title "The open counter, not a version of Usta" --notes-file scripts/usage/release.md
