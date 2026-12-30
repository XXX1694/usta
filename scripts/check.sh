#!/bin/sh
set -u
share="${1:-all}"
case "$share" in
  all | compile | lint | crates | window | window-built | window-share | window-list) ;;
  *) echo "usage: check.sh [compile | lint | crates | window | window-built | window-share | window-list]" >&2; exit 2 ;;
esac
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
[ "$share" = all ] || name="$name-$share"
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
    awk '/^error|\.\.\. FAILED$|^Diff in/ {print; next} /panicked at/ {print; left = 3; next} left > 0 && !/^(note:|stack|$)/ {print "  " $0; left--; next} {left = 0}' "$part" | head -n 90 | sed 's/^/    /'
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

run_tests() {
  if [ -n "${USTA_TEST_JOBS:-}" ] && [ "$USTA_TEST_JOBS" -gt 1 ] 2>/dev/null && [ -x ./scripts/run-tests.sh ]; then
    ./scripts/run-tests.sh "$@"
  else
    cargo test "$@"
  fi
}

tests() {
  case "$share" in
    crates)
      if [ -n "${USTA_CRATES:-}" ]; then
        for name in $USTA_CRATES; do set -- -p "$name" "$@"; done
      else
        set -- --workspace --exclude ade-ui "$@"
      fi
      run_tests "$@"
      ;;
    window) run_tests -p ade-ui --features driver "$@" ;;
    *) run_tests --workspace --features ade-ui/driver "$@" ;;
  esac
}

sharp() {
  told="$(USTA_TEST_JOBS=1 tests --test all --no-fail-fast -- --ignored --test-threads=1 sharp_ 2>&1)"
  code=$?
  echo "$told"
  [ "$code" -eq 0 ] && { [ "$share" = window ] || [ -n "${USTA_CRATES:-}" ] || echo "$told" | grep -q 'sharp_.* \.\.\. ok$'; }
}

compiles() {
  told="$(cargo clippy "$@" --all-targets --keep-going 2>&1)"
  code=$?
  echo "$told" | sed -E 's/^warning: (.*[^t])$/error: \1/'
  [ "$code" -eq 0 ] && ! echo "$told" | grep -q '^warning: '
}

say "commit         $commit"
[ "$share" = all ] || say "part           $share"
say "began          $(date -u +%Y-%m-%dT%H:%M:%SZ)"
if [ "$share" = compile ]; then
  step fmt cargo fmt --all -- --check
  step compiles compiles --workspace --features ade-ui/driver
  step as-released compiles --workspace
fi
if [ "$share" = all ] || [ "$share" = lint ]; then
  step fmt cargo fmt --all -- --check
  step no-comments ./scripts/no-comments.sh
  step crate-arrows ./scripts/crate-arrows.sh
  step clippy cargo clippy --workspace --all-targets --keep-going -- -D warnings
  step clippy-driver cargo clippy -p ade-ui --all-targets --keep-going --features driver -- -D warnings
fi
if [ "$share" = window ]; then step host cargo build -p ade-host; fi
case "$share" in
  window-built) step packed ./scripts/window-linux.sh pack ;;
  window-list) step list ./scripts/window-linux.sh list ;;
  window-share)
    step tests ./scripts/window-linux.sh share "${USTA_SHARE:?which share of the tests, as 1/6}"
    step tests-ran tests_ran
    ;;
esac
case "$share" in
  all | crates | window) runs=1 ;;
  *) runs="" ;;
esac
if [ -n "$runs" ] && [ -n "${USTA_WARM:-}" ]; then
  step built tests --no-run
elif [ -n "$runs" ]; then
  set -- --no-fail-fast -- --skip sharp_
  if [ "$(uname)" != Darwin ]; then
    while read -r name; do set -- "$@" --skip "$name"; done < "$root/scripts/only-on-the-mac.txt"
  fi
  step tests tests "$@"
  step tests-ran tests_ran
  if [ "$share" != crates ]; then step smoke smoke; fi
  if [ "$(uname)" = Darwin ]; then step sharp sharp; fi
fi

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
