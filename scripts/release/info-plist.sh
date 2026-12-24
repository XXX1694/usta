#!/bin/sh
set -eu
version="${1:?usage: info-plist.sh <version> <build>}"
build="${2:?}"
cat <<PLIST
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
