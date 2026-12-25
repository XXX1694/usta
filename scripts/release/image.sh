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
signature="$(codesign -dvv "$app" 2>&1)"
if [ "${USTA_SIGN:--}" != - ]; then
  echo "$signature" | grep -q "^Authority=Developer ID Application" || { echo "the app has no Developer ID" >&2; exit 1; }
  echo "$signature" | grep -q "flags=.*runtime" || { echo "the app has no hardened runtime" >&2; exit 1; }
  echo "$signature" | grep -q "^Timestamp=" || { echo "the signature has no time of Apple" >&2; exit 1; }
fi
if [ -n "${USTA_NOTARY:-}" ]; then
  xcrun stapler validate -q "$image"
  xcrun stapler validate -q "$app"
  spctl --assess --type execute -vv "$app" 2>&1 | grep -q "source=Notarized Developer ID"
fi
told() { /usr/libexec/PlistBuddy -c "Print $1" "$app/Contents/Info.plist"; }
is="$(told CFBundleShortVersionString) ($(told CFBundleVersion))"
[ "$is" = "$version ($build)" ] || { echo "the image holds $is, not $version ($build)" >&2; exit 1; }
host="$("$app/Contents/MacOS/usta-host" --version)"
[ "$host" = "usta-host $version" ] || { echo "the image holds ${host:-no usta-host}, not $version" >&2; exit 1; }
perl -e 'alarm 60; exec @ARGV' "$app/Contents/MacOS/Usta" --smoke --data "$room/smoke.db"
echo "the image holds $is and draws its first frame"
