#!/bin/sh
set -eu
program="${1:?usage: bench-rehearsal.sh <ade-bench> <empty folder> [window | small]}"
yard="${2:?usage: bench-rehearsal.sh <ade-bench> <empty folder> [window | small]}"
which="${3:-window}"
root="$(cd "$(dirname "$0")/.." && pwd)"
mkdir -p "$yard/home" "$yard/runs"
yard="$(cd "$yard" && pwd)"
real="$HOME"
export RUSTUP_HOME="${RUSTUP_HOME:-$real/.rustup}" CARGO_HOME="${CARGO_HOME:-$real/.cargo}"
export USTA_BENCH_LIBRARIES="${USTA_BENCH_LIBRARIES:-$real/.cache/usta-bench-libraries}"
export HOME="$yard/home" PATH="$root/crates/ade-bench/stand-in:$PATH" USTA_BENCH_SOURCES="$root"
: > "$HOME/.zshrc"
out="$yard/runs/window"
ledger="$yard/runs/live-runs.log"
failed=0

begin() {
  if [ "$which" = window ]; then
    "$program" window --out "$out" --repeat 1 "$@"
  else
    "$program" run --out "$out" --repeat 2 --tasks py-refactor,py-six-parsers,ts-coupons --variants after,after:light "$@"
  fi
}

expect() {
  if [ "$2" = "$3" ]; then echo "ok      $1: $2"; else echo "WRONG   $1: $2 instead of $3"; failed=1; fi
}

runs() { find "$out" -maxdepth 2 -name result.json 2>/dev/null | wc -l | tr -d ' '; }
counted() { if [ -f "$ledger" ]; then wc -l < "$ledger" | tr -d ' '; else echo 0; fi; }
wish() { echo "$1" > "$HOME/stand-in.json"; }

echo "== nothing starts in a dry run"
begin --dry | tee "$yard/dry.txt"
to_go="$(sed -n 's/^\([0-9]*\) live runs to go.*/\1/p' "$yard/dry.txt")"
all="$(grep -c 'minutes at most' "$yard/dry.txt")"
expect "runs counted by a dry run" "$(counted)" 0

echo "== the counter stops at its limit"
USTA_BENCH_MOST_RUNS=3 begin && failed=1
expect "runs after a limit of 3" "$(counted)" 3
expect "results after a limit of 3" "$(runs)" 3

echo "== a plan that has run out stops the window and loses only that run"
wish '{"limit_at": 4}'
USTA_BENCH_MOST_RUNS=140 begin --parallel 1 && failed=1
expect "runs when the plan ran out" "$(counted)" 4
expect "results when the plan ran out" "$(runs)" 3

echo "== a share of the plan stops the window before the next run"
wish '{"plan": 0.95}'
USTA_BENCH_MOST_RUNS=140 begin --parallel 1 && failed=1
expect "runs when 95 % of the plan are used" "$(counted)" 5
expect "results when 95 % of the plan are used" "$(runs)" 4

echo "== a stop from outside ends the agent as well"
wish '{"seconds": 40}'
USTA_BENCH_MOST_RUNS=140 begin --parallel 1 > "$yard/stopped.txt" 2>&1 &
under="$!"
for second in $(seq 1 120); do
  [ "$(counted)" = 5 ] || break
  sleep 1
done
sleep 3
kill -TERM "$(pgrep -P "$under" | head -n 1)"
wait "$under" && failed=1
cat "$yard/stopped.txt"
expect "agents left behind" "$(pgrep -f "$root/crates/ade-bench/stand-in/claude" | wc -l | tr -d ' ')" 0
expect "results after a stop from outside" "$(runs)" 4

echo "== the same command goes on where it stopped, a run that broke off comes again"
wish '{"unsolved": ["usta-proof after"], "breaks_at": 7}'
USTA_BENCH_MOST_RUNS=140 begin || failed=1
expect "results at the end" "$(runs)" "$all"
expect "runs counted in all, three were lost" "$(counted)" "$((to_go + 3))"

echo "== a finished folder starts nothing"
before="$(counted)"
begin > "$yard/again.txt" || failed=1
expect "runs of a finished folder" "$(counted)" "$before"
expect "rooms left in the yard" "$(find "$HOME/.cache/usta-bench" -mindepth 1 -maxdepth 1 | wc -l | tr -d ' ')" 0
exit "$failed"
