#!/bin/sh
set -eu
tag="${1:?usage: publish.sh <tag>}"
root="$(cd "$(dirname "$0")/.." && pwd)"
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
checked="$root/target/check/$commit.txt"
grep -Eq '^result +passed$' "$checked" 2>/dev/null || refuse "scripts/check.sh is not green on this commit"
walked="$root/target/walked/$commit.txt"
grep -Eq '^result +passed$' "$walked" 2>/dev/null || [ -n "$("$root/scripts/walked.sh" "$commit")" ] ||
  refuse "nobody walked this commit the way a person starts it (scripts/as-a-person.py)"

eval "$("$root/scripts/release/identity.sh")"
export USTA_SIGN USTA_NOTARY
USTA_BUILD="$build" "$root/scripts/bundle-macos.sh"
image="$root/target/bundle/Usta.dmg"
mv "$root/target/bundle/Usta-$version.dmg" "$image"
"$root/scripts/release/image.sh" "$image" "$version" "$build"
"$root/scripts/release/notes.sh" "$image" "$version" > "$root/target/bundle/notes.md"
if [ "$(git rev-parse HEAD)" != "$commit" ] || [ -n "$(git status --porcelain)" ]; then
  refuse "the tree changed while the image was made"
fi
git fetch --quiet --no-tags origin "+refs/heads/beta:refs/remotes/origin/beta"
"$root/scripts/release/upload.sh" "$tag" "$image"
shasum -a 256 "$image"
