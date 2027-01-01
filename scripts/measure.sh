#!/bin/sh
set -eu
usage="usage: measure.sh [build | frames | window | voice | all]"
part="${1:-all}"
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
PATH="$PATH:$HOME/.cargo/bin"
CARGO_INCREMENTAL=0
CARGO_TERM_COLOR=never
export PATH CARGO_INCREMENTAL CARGO_TERM_COLOR
before="${USTA_BEFORE:-v0.6.0-beta.30}"
kept="$root/target/measure"
mkdir -p "$kept"

built_in() {
  (cd "$1" && shift && CARGO_TARGET_DIR="$1" && export CARGO_TARGET_DIR && shift &&
    cargo test --release --no-run --message-format=json-render-diagnostics "$@") |
    sed -n 's/.*"executable":"\([^"]*\)".*/\1/p' | tail -n 1
}

builds_now() {
  [ -z "${USTA_KEEP_BUILDS:-}" ] || [ ! -x "$kept/perf-now" ] || return 0
  cp "$(built_in "$root" "$root/target" -p ade-ui --features ade-ui/code --test perf)" "$kept/perf-now"
}

builds_before() {
  [ ! -x "$kept/perf-before" ] || [ "$(cat "$kept/before.txt")" != "$before" ] || return 0
  yard="$kept/before"
  rm -rf "$yard"
  mkdir -p "$yard"
  git archive "$before" | tar -x -C "$yard"
  cp "$(built_in "$yard" "$yard/target" -p ade-ui --test perf)" "$kept/perf-before"
  rm -rf "$yard/target"
  echo "$before" > "$kept/before.txt"
}

builds_voice() {
  cp "$(built_in "$root" "$root/target" -p ade-voice --test all)" "$kept/voice"
}

case "$part" in
  build)
    case "${2:-all}" in
      now) builds_now ;;
      before) builds_before ;;
      voice) builds_voice ;;
      all) builds_now && builds_before && builds_voice ;;
      *) echo "$usage" >&2; exit 2 ;;
    esac
    ;;
  frames) exec python3 "$root/scripts/measure/frames.py" "$kept" ;;
  window) shift; exec python3 "$root/scripts/measure/window.py" "$kept" "$@" ;;
  voice) exec python3 "$root/scripts/measure/voice.py" "$kept" ;;
  all)
    said=0
    for one in frames voice window; do "$0" "$one" || said=1; done
    exit "$said"
    ;;
  *) echo "$usage" >&2; exit 2 ;;
esac
