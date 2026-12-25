#!/bin/sh
set -eu
missing=""
[ -n "${CERTIFICATE:-}" ] || missing="$missing USTA_CERTIFICATE"
[ -n "${CERTIFICATE_PASSWORD:-}" ] || missing="$missing USTA_CERTIFICATE_PASSWORD"
[ -n "${APPLE_ID:-}" ] || missing="$missing USTA_APPLE_ID"
[ -n "${APPLE_PASSWORD:-}" ] || missing="$missing USTA_APPLE_PASSWORD"
[ -n "${APPLE_TEAM:-}" ] || missing="$missing USTA_APPLE_TEAM"
if [ -n "$missing" ]; then
  echo "certificate=none"
  echo "not here:$missing. The image is signed, notarized and published by scripts/release/finish.sh on another Mac" >&2
  exit 0
fi
room="${RUNNER_TEMP:?this runs on GitHub only}"
keychain="$room/usta.keychain-db"
password="$(uuidgen)"
security create-keychain -p "$password" "$keychain"
security set-keychain-settings -lut 21600 "$keychain"
security unlock-keychain -p "$password" "$keychain"
echo "$CERTIFICATE" | base64 --decode > "$room/usta.p12"
security import "$room/usta.p12" -k "$keychain" -P "$CERTIFICATE_PASSWORD" -T /usr/bin/codesign >&2
rm "$room/usta.p12"
security set-key-partition-list -S apple-tool:,apple: -s -k "$password" "$keychain" >/dev/null
security list-keychains -d user -s "$keychain" login.keychain-db
security default-keychain -d user -s "$keychain"
xcrun notarytool store-credentials usta-notary --apple-id "$APPLE_ID" --password "$APPLE_PASSWORD" --team-id "$APPLE_TEAM" >&2
echo "certificate=here"
