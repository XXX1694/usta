#!/bin/sh
set -eu

root="$(cd "$(dirname "$0")/.." && pwd)"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -n 1)"
build="${USTA_BUILD:-$version}"
out="$root/target/bundle"
app="$out/Usta.app"
stage="$out/dmg"
dmg="$out/Usta-$version.dmg"

cargo build --release -p ade-ui --manifest-path "$root/Cargo.toml"

case "$app" in
  */target/bundle/Usta.app) rm -rf "$app" "$stage" "$dmg" ;;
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

cp -R "$app" "$stage/"
ln -s /Applications "$stage/Applications"
tries=1
until hdiutil create -quiet -volname Usta -srcfolder "$stage" -ov -format UDZO "$dmg"; do
  [ "$tries" -lt 4 ] || { echo "hdiutil failed $tries times" >&2; exit 1; }
  tries=$((tries + 1))
  sleep 5
done
rm -rf "$stage"
echo "$app"
echo "$dmg"
