#!/bin/sh
set -eu
app="${1:?usage: wrap.sh <Usta.app>}"
root="$(cd "$(dirname "$0")/../.." && pwd)"
version="$(/usr/libexec/PlistBuddy -c 'Print CFBundleShortVersionString' "$app/Contents/Info.plist")"
out="$root/target/bundle"
stage="$out/dmg"
dmg="$out/Usta-$version.dmg"
draft="$out/draft.dmg"
volume="$out/volume"

case "$stage" in
  */target/bundle/dmg) rm -rf "$stage" "$dmg" "$draft" ;;
  *) echo "unexpected folder: $stage" >&2; exit 1 ;;
esac
mkdir -p "$stage"
"$root/scripts/release/sign.sh" "$app/Contents/MacOS/usta-host"
"$root/scripts/release/sign.sh" "$app"

again() {
  tries=1
  until "$@"; do
    [ "$tries" -lt 4 ] || { echo "gave up after $tries tries: $1 $2" >&2; exit 1; }
    tries=$((tries + 1))
    sleep 5
  done
}

cp -R "$app" "$stage/"
ln -s /Applications "$stage/Applications"
mkdir -p "$stage/.background" "$volume"
cp "$root/assets/dmg/window.tiff" "$stage/.background/window.tiff"
cp "$root/assets/icon/usta-dark.icns" "$stage/.VolumeIcon.icns"
again hdiutil create -quiet -volname Usta -srcfolder "$stage" -ov -fs HFS+ -format UDRW "$draft"
hdiutil attach -quiet -nobrowse -noautoopen -mountpoint "$volume" "$draft"
trap 'hdiutil detach -quiet -force "$volume" || true' EXIT
info="$(python3 "$root/assets/dmg/layout.py" "$volume")"
xattr -wx com.apple.FinderInfo "$info" "$volume"
rm -rf "$volume/.fseventsd" "$volume/.Trashes"
again hdiutil detach -quiet "$volume"
trap - EXIT
again hdiutil convert -quiet "$draft" -ov -format UDZO -imagekey zlib-level=9 -o "$dmg"
rm -rf "$stage" "$draft"
rmdir "$volume"
"$root/scripts/release/sign.sh" "$dmg"
echo "$app"
echo "$dmg"
