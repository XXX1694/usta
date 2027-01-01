#!/bin/sh
set -eu
tag="${1:?usage: finish.sh <tag>}"
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"
refuse() { echo "$tag is not published: $1" >&2; exit 1; }

commit="$(git rev-parse HEAD)"
[ -z "$(git status --porcelain)" ] || refuse "there are uncommitted changes"
git fetch --quiet --no-tags origin "+refs/heads/beta:refs/remotes/origin/beta"
told="$(sh scripts/release/tag.sh "$tag")"
case "$told" in
  *published=true*) echo "$tag is published already"; exit 0 ;;
esac
build="$(echo "$told" | sed -n 's/^build=//p')"
version="$(echo "$tag" | sed 's/^v\(.*\)-beta\..*$/\1/')"

made="$(gh run list --workflow dmg --commit "$commit" --event push --limit 5 --json databaseId,headBranch --jq ".[] | select(.headBranch == \"$tag\") | .databaseId" | head -n 1)"
[ -n "$made" ] || refuse "GitHub has not built an image for it"
green="$("$root/scripts/green.sh" "$commit")"
if [ -z "$green" ]; then
  parts="$(gh run view "$made" --json jobs --jq '.jobs[] | select(.name | startswith("check / ")) | select(.conclusion != "skipped") | "\(.name | ltrimstr("check / ")) \(.conclusion)"')"
  for part in lint crates window; do
    echo "$parts" | grep -qx "$part success" || refuse "GitHub has no green check of $commit"
  done
  [ -z "$(echo "$parts" | grep -v ' success$')" ] || refuse "GitHub has no green check of $commit"
fi
if [ -z "$("$root/scripts/walked.sh" "$commit")" ]; then
  walk="$(gh run view "$made" --json jobs --jq '.jobs[] | select(.name | startswith("person / ")) | .conclusion')"
  [ "$walk" = success ] || refuse "nobody walked $commit the way a person starts it"
fi
ended="$(gh run view "$made" --json jobs --jq '.jobs[] | select(.name == "image") | .conclusion')"
[ "$ended" = success ] || refuse "the image of GitHub is not there yet (${ended:-it is being built})"

eval "$("$root/scripts/release/identity.sh")"
export USTA_SIGN USTA_NOTARY
[ "$USTA_SIGN" != - ] || refuse "this Mac has no Developer ID"
room="$(mktemp -d "${TMPDIR:-/tmp}/usta-finish.XXXXXX")"
mkdir "$room/disk"
trap 'hdiutil detach -quiet "$room/disk" 2>/dev/null || true; rm -rf "$room"' EXIT
gh run download "$made" --name Usta --dir "$room"
hdiutil attach -quiet -nobrowse -noautoopen -readonly -mountpoint "$room/disk" "$room/Usta.dmg"
app="$root/target/bundle/Usta.app"
case "$app" in
  */target/bundle/Usta.app) rm -rf "$app" ;;
  *) refuse "unexpected bundle path" ;;
esac
mkdir -p "$root/target/bundle"
rm -f "$root/target/bundle/Usta-names.txt.gz"
gh run download "$made" --name Usta-names --dir "$root/target/bundle" || echo "the run $made holds no names of the functions" >&2
ditto "$room/disk/Usta.app" "$app"
hdiutil detach -quiet "$room/disk"

"$root/scripts/release/wrap.sh" "$app"
image="$root/target/bundle/Usta.dmg"
mv "$root/target/bundle/Usta-$version.dmg" "$image"
"$root/scripts/release/image.sh" "$image" "$version" "$build"
"$root/scripts/release/notes.sh" "$image" "$version" > "$root/target/bundle/notes.md"
"$root/scripts/release/upload.sh" "$tag" "$image"
shasum -a 256 "$image"
