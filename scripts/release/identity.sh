#!/bin/sh
set -eu
identity="$(security find-identity -v -p codesigning | sed -n 's/^ *[0-9]*) \([0-9A-F]*\) "Developer ID Application: .*/\1/p' | head -n 1)"
echo "USTA_SIGN=${identity:--}"
if [ -n "$identity" ] && xcrun notarytool history --keychain-profile usta-notary >/dev/null 2>&1; then
  echo "USTA_NOTARY=usta-notary"
else
  echo "USTA_NOTARY="
fi
