#!/bin/sh
set -eu
team="${1:?usage: trial-certificate.sh <team>}"
[ "${GITHUB_ACTIONS:-}" = true ] || { echo "this runs on GitHub only" >&2; exit 1; }
room="$RUNNER_TEMP/trial"
keychain="$room/trial.keychain-db"
password="$(uuidgen)"
name="Usta Trial"
mkdir "$room"
cat > "$room/wanted" <<WANTED
[req]
prompt = no
distinguished_name = named
x509_extensions = meant
[named]
CN = $name
OU = $team
[meant]
basicConstraints = critical,CA:false
keyUsage = critical,digitalSignature
extendedKeyUsage = critical,codeSigning
WANTED
/usr/bin/openssl req -x509 -newkey rsa:2048 -nodes -days 2 -config "$room/wanted" -keyout "$room/key" -out "$room/certificate" 2>/dev/null
/usr/bin/openssl pkcs12 -export -name "$name" -inkey "$room/key" -in "$room/certificate" -out "$room/both.p12" -passout "pass:$password"
security create-keychain -p "$password" "$keychain"
security set-keychain-settings -lut 7200 "$keychain"
security unlock-keychain -p "$password" "$keychain"
security import "$room/both.p12" -k "$keychain" -P "$password" -T /usr/bin/codesign >&2
security set-key-partition-list -S apple-tool:,apple: -s -k "$password" "$keychain" >/dev/null
security list-keychains -d user -s "$keychain" login.keychain-db
sudo security add-trusted-cert -d -r trustRoot -p codeSign -k /Library/Keychains/System.keychain "$room/certificate"
rm "$room/key" "$room/both.p12"
security find-identity -v -p codesigning "$keychain" >&2
echo "USTA_TRIAL_SIGN=$name"
echo "USTA_TRIAL_TEAM=$team"
