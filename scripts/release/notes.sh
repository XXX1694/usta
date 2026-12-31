#!/bin/sh
set -eu
image="${1:?usage: notes.sh <image> <version>}"
version="${2:?usage: notes.sh <image> <version>}"
sed -n "s/^$version|\([a-z][a-z]\)|\(.*\)$/<!-- usta \1: \2 -->/p" "$(dirname "$0")/headlines.txt"
sh "$(dirname "$0")/whats-new.sh" "$version"
echo "For macOS 13 or newer on Apple Silicon. Rust is not needed."
echo
if xcrun stapler validate -q "$image" >/dev/null 2>&1; then
  echo "1. Download \`Usta.dmg\`, open it and drag Usta into Applications."
  echo "2. Open Usta. It is signed with a Developer ID and checked by Apple."
  exit 0
fi
echo "1. Download \`Usta.dmg\`, open it and drag Usta into Applications."
if codesign -dv "$image" 2>&1 | grep -Eq "^TeamIdentifier=[A-Z0-9]{10}$"; then
  echo "2. Open Usta. It is signed with a Developer ID, but Apple has not checked this image, so macOS asks the first time."
else
  echo "2. Open Usta. It is not signed, so macOS says the first time that it cannot check the app."
fi
echo "3. Open System Settings → Privacy & Security, find Usta at the bottom and press Open Anyway."
