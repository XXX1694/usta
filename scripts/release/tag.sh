#!/bin/sh
set -eu
tag="${1:?usage: tag.sh <tag>}"
cd "$(dirname "$0")/../.."
refuse() { echo "$tag is not published: $1" >&2; exit 1; }

build="$(sh scripts/release/build-of.sh "$tag")"
named="$(git rev-parse --verify --quiet "refs/tags/$tag^{commit}")" || refuse "there is no such tag here"
[ "$named" = "$(git rev-parse HEAD)" ] || refuse "it names another commit than the one that is checked out"
there="$(gh api "repos/{owner}/{repo}/commits/tags/$tag" --jq .sha 2>/dev/null)" || refuse "the tag is not on GitHub"
[ "$there" = "$named" ] || refuse "the tag on GitHub names another commit"
git merge-base --is-ancestor HEAD refs/remotes/origin/beta || refuse "its commit is not in beta"

out="$(gh release list --exclude-drafts --limit 1000 --json tagName --jq '.[].tagName')" || refuse "the releases cannot be read"
echo "build=$build"
if echo "$out" | grep -qxF "$tag"; then
  echo "published=true"
  exit 0
fi
version="${tag#v}"
newer="$(echo "$out" | awk -v version="${version%-beta.*}" -v build="$build" '
  function weight(text, part) { split(text, part, "."); return part[1] * 1000000 + part[2] * 1000 + part[3] }
  /^v[0-9]+\.[0-9]+\.[0-9]+-beta\.[0-9]+$/ {
    split(substr($0, 2), told, "-beta.")
    if (told[2] + 0 >= build + 0 || weight(told[1]) > weight(version)) { print; exit }
  }')"
[ -z "$newer" ] || refuse "$newer is out already and is not older"
echo "published=false"
