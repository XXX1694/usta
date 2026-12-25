#!/bin/sh
set -u
if [ "${1:-}" = -h ]; then
  echo "usage: load.sh [crate] [copies] [rounds] [tests]..."
  exit 0
fi
crate="${1:-ade-git}"
copies="${2:-30}"
rounds="${3:-2}"
if [ "$#" -gt 3 ]; then shift 3; else set -- checks_that_stash:: a_reset_made_by_the_check a_mark_that_a_killed meanwhile::; fi

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root" || exit 1
PATH="$PATH:$HOME/.cargo/bin"
CARGO_INCREMENTAL=0
CARGO_TERM_COLOR=never
CARGO_TARGET_DIR="$root/target"
export PATH CARGO_INCREMENTAL CARGO_TERM_COLOR CARGO_TARGET_DIR

kept="$CARGO_TARGET_DIR/load"
report="$kept/report.txt"
failures="$kept/failures.log"
rm -rf "$kept"
mkdir -p "$kept"
: > "$report"
: > "$failures"
room="$(mktemp -d)"
mkdir "$room/tmp"
hogs=

say() { echo "$1" | tee -a "$report"; }

left_behind() { ps -Ao pid=,command= | grep -F "$room/tmp" | grep -v grep | awk '{print $1}'; }

finish() {
  [ -z "$hogs" ] || kill $hogs 2> /dev/null
  hogs=
  for signal in TERM KILL; do
    still="$(left_behind)"
    [ -n "$still" ] || break
    kill -"$signal" $still 2> /dev/null
    sleep 1
  done
}
trap finish EXIT
trap 'exit 130' INT TERM

copy() {
  said="$room/$1"
  echo "$2" > "$said.name"
  code=0
  mkdir "$room/tmp/$1"
  for binary in $binaries; do
    (cd "$root/crates/$crate" && TMPDIR="$room/tmp/$1" "$binary" "$2") >> "$said.out" 2>&1 || code=1
  done
  echo "$code" > "$said.code"
}

outs_of() {
  for name in "$room"/*.name; do
    [ "$(cat "$name")" != "$1" ] || echo "${name%.name}.out"
  done
}

say "commit         $(git rev-parse HEAD)"
say "crate          $crate"
case "$crate" in ade-ui) features="--features driver" ;; *) features= ;; esac
built="$kept/build.log"
if ! cargo test -p "$crate" $features --no-run > "$built" 2>&1; then
  grep -A 8 '^error' "$built" | head -n 60
  say "result         failed, it does not build"
  exit 1
fi
binaries="$(sed -n 's/^ *Executable .*(\(.*\))$/\1/p' "$built" | sed "s|^\([^/]\)|$root/\1|")"

cores="$(sysctl -n hw.ncpu)"
for _ in $(seq $((cores * 2))); do
  yes > /dev/null &
  hogs="$hogs $!"
done
say "load           $((cores * 2)) yes on $cores cores, $copies copies at once, $rounds rounds"

result=passed
round=1
while [ "$round" -le "$rounds" ]; do
  number=0
  runs=
  while [ "$number" -lt "$copies" ]; do
    for wanted in "$@"; do
      [ "$number" -lt "$copies" ] || break
      number=$((number + 1))
      copy "$round-$number" "$wanted" &
      runs="$runs $!"
    done
  done
  sleep 5
  say "round $round        load $(sysctl -n vm.loadavg)"
  wait $runs
  round=$((round + 1))
done

for wanted in "$@"; do
  good=0
  bad=0
  for out in $(outs_of "$wanted"); do
    if [ "$(cat "${out%.out}.code")" = 0 ]; then
      good=$((good + 1))
    else
      bad=$((bad + 1))
      awk '/^---- /{told = 1} told' "$out" >> "$failures"
    fi
  done
  ran="$(cat $(outs_of "$wanted") /dev/null | awk '/^test result:/ {ran += $4 + $6} END {print ran + 0}')"
  slowest="$(cat $(outs_of "$wanted") /dev/null | sed -n 's/^test result.*finished in \([0-9.]*\)s$/\1/p' | sort -n | tail -n 1)"
  say "$wanted $good good, $bad bad, $ran tests ran, slowest ${slowest:-0} s"
  [ "$bad" -eq 0 ] && [ "$ran" -gt 0 ] || result=failed
done
cat "$room"/*.out | sed -n 's/^test \(.*\) \.\.\. FAILED$/\1/p' | sort | uniq -c | while read -r times name; do
  say "    failed $times times: $name"
done
say "left behind    $(left_behind | wc -l | tr -d ' ') processes"
say "result         $result"
[ "$result" = passed ]
