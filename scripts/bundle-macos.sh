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

cut="$(printf '\037')"
registry="${CARGO_HOME:-$HOME/.cargo}"
CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$HOME=/home$cut--remap-path-prefix=$registry=/cargo$cut--remap-path-prefix=$root=/usta"
export CARGO_ENCODED_RUSTFLAGS
export CFLAGS="${CFLAGS:-} -ffile-prefix-map=$registry=/cargo"
cargo build --release -p ade-ui --manifest-path "$root/Cargo.toml"

case "$app" in
  */target/bundle/Usta.app) rm -rf "$app" "$stage" "$dmg" "$draft" ;;
  *) echo "unexpected bundle path: $app" >&2; exit 1 ;;
esac

mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$stage"
cp "$root/target/release/ade-ui" "$app/Contents/MacOS/Usta"
cp "$root/assets/icon/usta-dark.icns" "$app/Contents/Resources/Usta.icns"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Usta</string>
  <key>CFBundleDisplayName</key><string>Usta</string>
  <key>CFBundleIdentifier</key><string>dev.usta.app</string>
  <key>CFBundleExecutable</key><string>Usta</string>
  <key>CFBundleIconFile</key><string>Usta</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$build</string>
  <key>LSMinimumSystemVersion</key><string>13.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.developer-tools</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSPrincipalClass</key><string>NSApplication</string>
</dict>
</plist>
PLIST
plutil -lint "$app/Contents/Info.plist" >/dev/null
codesign --force --sign - "$app"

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
echo "$app"
echo "$dmg"
