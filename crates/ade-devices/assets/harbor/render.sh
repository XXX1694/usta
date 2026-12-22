#!/bin/zsh
set -e
here="${0:A:h}"
chrome="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
work="$(mktemp -d)"
for screen in sign-in face-id trips currency; do
  "$chrome" --headless --disable-gpu --hide-scrollbars --user-data-dir="$work/profile" \
    --force-device-scale-factor=3 --window-size=402,874 \
    --screenshot="$work/$screen.png" "file://$here/$screen.html" 2>/dev/null
  ffmpeg -loglevel error -y -i "$work/$screen.png" -frames:v 1 -pix_fmt rgb24 \
    -compression_level 100 -pred mixed "$here/$screen.png"
done
