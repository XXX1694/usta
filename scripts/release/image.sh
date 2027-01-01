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
is_signed() {
  what="$(basename "$1")"
  signature="$(codesign -dvv "$1" 2>&1)"
  says() { echo "$signature" | grep -q "$1" || { echo "$what $2" >&2; exit 1; }; }
  says "^Identifier=$2\$" "is signed under another name than $2"
  [ "${USTA_SIGN:--}" != - ] || return 0
  says "^Authority=Developer ID Application" "has no Developer ID"
  says "flags=.*runtime" "has no hardened runtime"
  says "^Timestamp=" "has no time of Apple in its signature"
}
team_of() { codesign -dvv "$1" 2>&1 | sed -n 's/^TeamIdentifier=//p'; }
is_signed "$app" dev.usta.app
is_signed "$app/Contents/MacOS/usta-host" usta-host
[ "$(team_of "$app")" = "$(team_of "$app/Contents/MacOS/usta-host")" ] || { echo "Usta and usta-host are signed by two teams" >&2; exit 1; }
for program in Usta usta-host; do
  named="$(nm --defined-only "$app/Contents/MacOS/$program" 2>/dev/null | wc -l | tr -d ' ')"
  [ "$named" -lt 100 ] || { echo "$program carries $named names, scripts/release/names.sh takes them into Usta-names.txt.gz" >&2; exit 1; }
done
python3 "$(dirname "$0")/once.py" "$app/Contents/MacOS/Usta" "$(dirname "$0")/../../crates"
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
LC_ALL=C grep -qa factory_constructor_signature "$app/Contents/MacOS/Usta" || { echo "the image holds no grammars, it was built without the feature code" >&2; exit 1; }
perl -e 'alarm 60; exec @ARGV' "$app/Contents/MacOS/Usta" --smoke --data "$room/smoke.db"
echo "the image holds $is and draws its first frame"
