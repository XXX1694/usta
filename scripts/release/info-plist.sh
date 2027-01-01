#!/bin/sh
set -eu
version="${1:?usage: info-plist.sh <version> <build>}"
build="${2:?}"
root="$(cd "$(dirname "$0")/../.." && pwd)"
kazakh=""
if grep -qs "KAZAKH_IS_READY: bool = true;" "$root/crates/ade-words/src/tongue.rs"; then
  kazakh="<string>kk</string>"
fi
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
  <key>CFBundleDevelopmentRegion</key><string>en</string>
  <key>CFBundleLocalizations</key><array><string>en</string><string>ru</string>$kazakh</array>
  <key>CFBundleURLTypes</key><array><dict>
    <key>CFBundleURLName</key><string>dev.usta.app</string>
    <key>CFBundleTypeRole</key><string>Viewer</string>
    <key>CFBundleURLSchemes</key><array><string>usta</string></array>
  </dict></array>
  <key>LSMinimumSystemVersion</key><string>13.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.developer-tools</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSAppleEventsUsageDescription</key><string>A program you run in Usta wants to control another app.</string>
  <key>NSMicrophoneUsageDescription</key><string>Usta listens while you dictate, and a program you run may use the microphone.</string>
  <key>NSCameraUsageDescription</key><string>Usta shows the screen of an iPhone on a cable, which macOS treats as a camera; a program you run may use the camera too.</string>
  <key>NSDesktopFolderUsageDescription</key><string>Your project, or a program you run in Usta, needs files on the Desktop.</string>
  <key>NSDocumentsFolderUsageDescription</key><string>Your project, or a program you run in Usta, needs files in Documents.</string>
  <key>NSDownloadsFolderUsageDescription</key><string>Your project, or a program you run in Usta, needs files in Downloads.</string>
  <key>NSRemovableVolumesUsageDescription</key><string>Your project, or a program you run in Usta, needs files on this disk.</string>
  <key>NSNetworkVolumesUsageDescription</key><string>Your project, or a program you run in Usta, needs files on this server.</string>
  <key>NSLocalNetworkUsageDescription</key><string>Preview and the programs you run in Usta talk to devices of your network.</string>
  <key>NSPrincipalClass</key><string>NSApplication</string>
</dict>
</plist>
PLIST
