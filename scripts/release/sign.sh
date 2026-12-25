#!/bin/sh
set -eu
what="${1:?usage: sign.sh <app or image>}"
identity="${USTA_SIGN:--}"
host=
case "$what" in */usta-host) host=1 ;; esac
if [ "$identity" = - ]; then
  case "$what" in *.dmg) exit 0 ;; esac
  exec codesign --force ${host:+--identifier usta-host} --sign - "$what"
fi
if [ -n "$host" ]; then
  exec codesign --force --options runtime --timestamp --identifier usta-host --sign "$identity" "$what"
fi
case "$what" in
  *.dmg) codesign --force --timestamp --sign "$identity" "$what" ;;
  *)
    codesign --force --options runtime --timestamp \
      --entitlements "$(dirname "$0")/entitlements.plist" --sign "$identity" "$what"
    ;;
esac
[ -n "${USTA_NOTARY:-}" ] || exit 0
room="$(mktemp -d "${TMPDIR:-/tmp}/usta-notary.XXXXXX")"
trap 'rm -rf "$room"' EXIT
sent="$what"
case "$what" in
  *.app)
    sent="$room/Usta.zip"
    ditto -c -k --keepParent "$what" "$sent"
    ;;
esac
xcrun notarytool submit "$sent" --keychain-profile "$USTA_NOTARY" --wait --timeout 30m > "$room/told" 2>&1 || true
if ! grep -q "status: Accepted" "$room/told"; then
  cat "$room/told" >&2
  id="$(sed -n 's/^ *id: *//p' "$room/told" | head -n 1)"
  [ -z "$id" ] || xcrun notarytool log "$id" --keychain-profile "$USTA_NOTARY" >&2 || true
  echo "Apple did not notarize $(basename "$what")" >&2
  exit 1
fi
tries=1
until xcrun stapler staple -q "$what"; do
  [ "$tries" -lt 6 ] || { echo "the ticket of Apple for $(basename "$what") did not come" >&2; exit 1; }
  tries=$((tries + 1))
  sleep "${USTA_STAPLE_PAUSE:-15}"
done
