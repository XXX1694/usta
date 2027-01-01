#!/bin/sh
set -eu
cd "$(dirname "$0")"
cask=Casks/usta.rb

refuse()
{
  echo "the cask stays as it is: $1" >&2
  exit 1
}

told="$(gh api repos/XXX1694/usta/releases/latest --jq '[.tag_name, (.assets[] | select(.name == "Usta.dmg") | .digest)] | @tsv')"
printf '%s\n' "${told}" | awk 'END { exit NR != 1 }' || refuse "GitHub answered in more than one line"
tag="$(printf '%s\n' "${told}" | cut -f 1)"
digest="$(printf '%s\n' "${told}" | cut -f 2)"
printf '%s\n' "${tag}" | grep -Eqx 'v[0-9]+\.[0-9]+\.[0-9]+-beta\.[1-9][0-9]*' || refuse "the newest release is named ${tag:-nothing}, not v<version>-beta.<number>"
printf '%s\n' "${digest}" | grep -Eqx 'sha256:[0-9a-f]{64}' || refuse "GitHub gave no hash for the Usta.dmg of ${tag}"

version="${tag#v}"
version="${version%-beta.*},${tag##*-beta.}"
hash="${digest#sha256:}"
VERSION="${version}" HASH="${hash}" perl -pi -e 's/^  version "[^"]*"$/  version "$ENV{VERSION}"/; s/^  sha256 "[^"]*"$/  sha256 "$ENV{HASH}"/' "${cask}"
grep -qx "  version \"${version}\"" "${cask}" || refuse "it has no line of the version"
grep -qx "  sha256 \"${hash}\"" "${cask}" || refuse "it has no line of the hash"
echo "${version}"
