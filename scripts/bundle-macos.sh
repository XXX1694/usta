#!/bin/sh
set -eu

root="$(cd "$(dirname "$0")/.." && pwd)"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -n 1)"
build="${USTA_BUILD:-$version}"
out="$root/target/bundle"
app="$out/Usta.app"

export CARGO_TARGET_DIR="$root/target"
cut="$(printf '\037')"
registry="${CARGO_HOME:-$HOME/.cargo}"
CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$HOME=/home$cut--remap-path-prefix=$registry=/cargo$cut--remap-path-prefix=$root=/usta"
export CARGO_ENCODED_RUSTFLAGS
export CFLAGS="${CFLAGS:-} -ffile-prefix-map=$registry=/cargo"
cargo build --release -p ade-ui -p ade-host --features ade-ui/code --manifest-path "$root/Cargo.toml"

case "$app" in
  */target/bundle/Usta.app) rm -rf "$app" ;;
  *) echo "unexpected bundle path: $app" >&2; exit 1 ;;
esac

mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$root/target/release/ade-ui" "$app/Contents/MacOS/Usta"
cp "$root/target/release/usta-host" "$app/Contents/MacOS/usta-host"
cp "$root/assets/icon/usta-dark.icns" "$app/Contents/Resources/Usta.icns"
"$root/target/release/ade-ui" --write-sounds "$app/Contents/Resources"
"$root/scripts/release/info-plist.sh" "$version" "$build" > "$app/Contents/Info.plist"
for tongue in "$root"/assets/tongues/*.lproj; do
  code="$(basename "$tongue" .lproj)"
  if grep -q "<string>$code</string>" "$app/Contents/Info.plist"; then
    cp -R "$tongue" "$app/Contents/Resources/"
  fi
done
plutil -lint "$app/Contents/Info.plist" >/dev/null
"$root/scripts/release/names.sh" "$app" "$out/Usta-names.txt.gz" >/dev/null
exec "$root/scripts/release/wrap.sh" "$app"
