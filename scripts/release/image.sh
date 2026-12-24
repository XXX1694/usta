#!/bin/sh
set -eu
image="${1:?usage: image.sh <image> <version> <build>}"
version="${2:?}"
build="${3:?}"
room="$(mktemp -d "${TMPDIR:-/tmp}/usta-image.XXXXXX")"
mkdir "$room/disk"
hdiutil attach -quiet -nobrowse -noautoopen -readonly -mountpoint "$room/disk" "$image"
trap 'hdiutil detach -quiet "$room/disk"; rm -rf "$room"' EXIT
app="$room/disk/Usta.app"
codesign --verify --deep --strict "$app"
told() { /usr/libexec/PlistBuddy -c "Print $1" "$app/Contents/Info.plist"; }
is="$(told CFBundleShortVersionString) ($(told CFBundleVersion))"
[ "$is" = "$version ($build)" ] || { echo "the image holds $is, not $version ($build)" >&2; exit 1; }
perl -e 'alarm 60; exec @ARGV' "$app/Contents/MacOS/Usta" --smoke --data "$room/smoke.db"
echo "the image holds $is, signed, and draws its first frame"
