#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
root="$PWD"
room="$root/target/window"
of_the_mac="$root/scripts/window-only-on-the-mac.txt"
longest=45
longest_share=180
at_once=8
long='^(without_a_mouse|one_filled)::'

built() {
  cargo test -p ade-ui -p ade-host --features ade-ui/driver --lib --test all --no-run --message-format=json-render-diagnostics |
    jq -r 'select(.reason == "compiler-artifact" and .profile.test and .executable != null and (.target.src_path | contains("/ade-ui/"))) | .executable' |
    sed "s|^$root/||" | sort -u
}

names() {
  program="$1"
  "$root/$program" --list --format terse 2>/dev/null | sed -n 's/: test$//p' | sort > "$room/all"
  "$root/$program" --list --format terse --ignored 2>/dev/null | sed -n 's/: test$//p' | sort > "$room/asleep"
  comm -23 "$room/all" "$room/asleep"
}

runs() {
  [ -s "$2" ] || return 0
  (cd crates/ade-ui && xargs "$root/$1" "--test-threads=$3" --exact < "$2")
}

runs_long() {
  [ -s "$2" ] || return 0
  failed=0
  while IFS= read -r name; do
    echo "long $name"
    if ! (cd crates/ade-ui && timeout "$longest_share" "$root/$1" --exact "$name"); then
      echo "long failed: $name"
      failed=1
    fi
  done < "$2"
  return "$failed"
}

belongs_to_the_mac() {
  awk 'NR == FNR { if (/::$/) under[$0]; else one[$0]; next }
    { mac = $0 in one; for (it in under) if (index($0, it) == 1) mac = 1 }
    mac == wanted' wanted="$1" "$of_the_mac" -
}

case "${1:-}" in
  pack)
    mkdir -p "$room"
    built > "$room/programs"
    [ "$(wc -l < "$room/programs")" -ge 2 ] || { echo "error: the tests of the window were not built" >&2; exit 1; }
    tar --zstd -cf target/window.tar.zst -T "$room/programs" target/debug/ade-ui target/debug/usta-host target/window/programs
    ls -l target/window.tar.zst
    ;;
  share)
    share="${2:?usage: window-linux.sh share <which>/<of>}"
    failed=0
    for program in $(cat "$room/programs"); do
      names "$program" | belongs_to_the_mac 0 | awk -v which="${share%/*}" -v of="${share#*/}" 'NR % of == which % of' > "$room/mine"
      grep -E "$long" "$room/mine" > "$room/long" || true
      grep -vE "$long" "$room/mine" > "$room/short" || true
      runs "$program" "$room/short" 3 || failed=1
      runs_long "$program" "$room/long" > "$room/told" 2>&1 || failed=1
      cat "$room/told"
    done
    exit "$failed"
    ;;
  list)
    failed=0
    for program in $(cat "$room/programs"); do names "$program"; done > "$room/known"
    while read -r name; do
      case "$name" in
        *::) grep -q "^$name" "$room/known" ;;
        *) grep -qx "$name" "$room/known" ;;
      esac || { echo "error: no test is called $name"; failed=1; }
    done < "$of_the_mac"
    for program in $(cat "$room/programs"); do
      names "$program" | belongs_to_the_mac 1 | sed "s|^|$root/$program |"
    done > "$room/theirs"
    (cd crates/ade-ui && xargs -P "$at_once" -L 1 sh -c 'timeout "$0" "$1" --exact "$2" > /dev/null 2>&1 && echo "error: $2 does not need a Mac"; true' "$longest" < "$room/theirs") > "$room/needless"
    [ ! -s "$room/needless" ] || { cat "$room/needless"; failed=1; }
    echo "$(wc -l < "$room/theirs") of $(wc -l < "$room/known") tests need a Mac"
    exit "$failed"
    ;;
  *)
    echo "usage: window-linux.sh pack | share <which>/<of> | list" >&2
    exit 2
    ;;
esac
