#!/bin/sh
set -u
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root" || exit 1
PATH="$PATH:$HOME/.cargo/bin"
CARGO_INCREMENTAL=0
CARGO_TERM_COLOR=never
CARGO_TARGET_DIR="$root/target"
export PATH CARGO_INCREMENTAL CARGO_TERM_COLOR CARGO_TARGET_DIR

target="$CARGO_TARGET_DIR"
kept="$target/check"
changes() { git status --porcelain; }
stands_at() { git rev-parse HEAD; }

sha="$(stands_at)" || exit 1
if [ -z "$(changes)" ]; then
  name="$sha"
  commit="$sha"
else
  name="uncommitted"
  commit="none, there are uncommitted changes on $sha"
fi
report="$kept/$name.txt"
log="$kept/$name.log"
draft="$kept/$name.draft"
mkdir -p "$kept"
rm -f "$report" "$draft"
: > "$log"

began="$(date +%s)"
result=passed

say() { echo "$1" | tee -a "$draft"; }

step() {
  title="$1"
  shift
  part="$kept/$name.part"
  since="$(date +%s)"
  if "$@" > "$part" 2>&1; then verdict=ok; else verdict=FAILED; result=failed; fi
  { echo "== $title: $*"; cat "$part"; } >> "$log"
  say "$(printf '%-14s %-6s %5s s' "$title" "$verdict" "$(($(date +%s) - since))")"
  if [ "$verdict" = FAILED ]; then
    awk '/^error|\.\.\. FAILED$|^Diff in/ {print; next} /panicked at/ {print; left = 3; next} left > 0 && !/^(note:|stack|$)/ {print "  " $0; left--; next} {left = 0}' "$part" | head -n 60 | sed 's/^/    /'
  fi
  rm -f "$part"
}

smoke() {
  told="$(perl -e 'alarm 60; exec @ARGV' "$target/debug/ade-ui" --smoke 2>&1)"
  code=$?
  echo "$told"
  [ "$code" -eq 0 ] && echo "$told" | grep -q '^SMOKE_OK'
}

tests_ran() { awk '/^test result:/ {ran += $4 + $6} END {print ran + 0; exit !ran}' "$log"; }

sharp() {
  told="$(cargo test --workspace --features ade-ui/driver --test all --no-fail-fast -- --ignored --test-threads=1 sharp_ 2>&1)"
  code=$?
  echo "$told"
  [ "$code" -eq 0 ] && echo "$told" | grep -q 'sharp_.* \.\.\. ok$'
}

say "commit         $commit"
say "began          $(date -u +%Y-%m-%dT%H:%M:%SZ)"
step fmt cargo fmt --all -- --check
step clippy cargo clippy --workspace --all-targets -- -D warnings
step clippy-driver cargo clippy -p ade-ui --all-targets --features driver -- -D warnings
step tests cargo test --workspace --features ade-ui/driver --no-fail-fast -- --skip sharp_
step tests-ran tests_ran
step smoke smoke
step sharp sharp

tests="$(awk '/^test result:/ {passed += $4; failed += $6; ignored += $8}
  END {printf "passed %d, failed %d, ignored %d", passed, failed, ignored}' "$log")"
say "counted        $tests"
say "disk           $(du -sh "$target" | awk '{print $1}')"
say "took           $(($(date +%s) - began)) s"
if [ "$commit" = "$sha" ] && { [ "$(stands_at)" != "$sha" ] || [ -n "$(changes)" ]; }; then
  say "changed        the tree is not $sha any more"
  result=failed
fi
say "result         $result"
mv "$draft" "$report"
echo "$report"
[ "$result" = passed ]
