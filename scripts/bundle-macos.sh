#!/bin/sh
set -eu

root="$(cd "$(dirname "$0")/.." && pwd)"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -n 1)"
build="${USTA_BUILD:-$version}"
out="$root/target/bundle"
app="$out/Usta.app"
stage="$out/dmg"
dmg="$out/Usta-$version.dmg"
draft="$out/draft.dmg"
volume="$out/volume"

export CARGO_TARGET_DIR="$root/target"
cut="$(printf '\037')"
registry="${CARGO_HOME:-$HOME/.cargo}"
CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$HOME=/home$cut--remap-path-prefix=$registry=/cargo$cut--remap-path-prefix=$root=/usta"
export CARGO_ENCODED_RUSTFLAGS
export CFLAGS="${CFLAGS:-} -ffile-prefix-map=$registry=/cargo"
cargo build --release -p ade-ui -p ade-host --manifest-path "$root/Cargo.toml"

case "$app" in
  */target/bundle/Usta.app) rm -rf "$app" "$stage" "$dmg" "$draft" ;;
  *) echo "unexpected bundle path: $app" >&2; exit 1 ;;
esac

mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$stage"
cp "$root/target/release/ade-ui" "$app/Contents/MacOS/Usta"
cp "$root/target/release/usta-host" "$app/Contents/MacOS/usta-host"
cp "$root/assets/icon/usta-dark.icns" "$app/Contents/Resources/Usta.icns"
"$root/scripts/release/info-plist.sh" "$version" "$build" > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist" >/dev/null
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
