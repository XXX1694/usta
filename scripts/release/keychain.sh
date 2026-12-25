#!/bin/sh
set -eu
if [ -z "${CERTIFICATE:-}" ]; then
  echo "no certificate here: the image is not signed and is not published"
  exit 0
fi
room="${RUNNER_TEMP:?this runs on GitHub only}"
keychain="$room/usta.keychain-db"
password="$(uuidgen)"
security create-keychain -p "$password" "$keychain"
security set-keychain-settings -lut 21600 "$keychain"
security unlock-keychain -p "$password" "$keychain"
echo "$CERTIFICATE" | base64 --decode > "$room/usta.p12"
security import "$room/usta.p12" -k "$keychain" -P "$CERTIFICATE_PASSWORD" -T /usr/bin/codesign
rm "$room/usta.p12"
security set-key-partition-list -S apple-tool:,apple: -s -k "$password" "$keychain" >/dev/null
security list-keychains -d user -s "$keychain" login.keychain-db
security default-keychain -d user -s "$keychain"
[ -n "${APPLE_ID:-}" ] || exit 0
xcrun notarytool store-credentials usta-notary --apple-id "$APPLE_ID" --password "$APPLE_PASSWORD" --team-id "$APPLE_TEAM"
