#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
mac=aarch64-apple-darwin
tools="$PWD/target/tools"
mkdir -p "$tools/sdk"
cat > "$tools/clang" <<'TOOL'
#!/bin/sh
for word in "$@"; do
  case "$word" in
    -E | --version | -v) exec /usr/bin/clang "$@" ;;
  esac
done
while [ $# -gt 0 ]; do
  if [ "$1" = -o ]; then : > "$2"; fi
  shift
done
TOOL
cat > "$tools/ar" <<'TOOL'
#!/bin/sh
: >> "$2"
TOOL
printf '#!/bin/sh\necho 15.0\n' > "$tools/xcrun"
chmod +x "$tools/clang" "$tools/ar" "$tools/xcrun"
PATH="$tools:$PATH"
CC_aarch64_apple_darwin="$tools/clang"
AR_aarch64_apple_darwin="$tools/ar"
SDKROOT="$tools/sdk"
MACOSX_DEPLOYMENT_TARGET=11.0
CARGO_BUILD_TARGET="$mac"
export PATH CC_aarch64_apple_darwin AR_aarch64_apple_darwin SDKROOT MACOSX_DEPLOYMENT_TARGET CARGO_BUILD_TARGET

shaders() { find "target/$mac" -type d -name out 2>/dev/null | grep apple || true; }
drawn() {
  [ -n "$(shaders)" ] || return 1
  for out in $(shaders); do [ -f "$out/stitched_shaders.metal" ] || return 1; done
}

if ! drawn; then
  cargo clippy --workspace --all-targets --keep-going > /dev/null 2>&1 || true
  for out in $(shaders); do
    : > "$out/shaders.metallib"
    : > "$out/stitched_shaders.metal"
  done
fi
exec "$@"
