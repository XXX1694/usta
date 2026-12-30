#!/bin/sh
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root" || exit 1
PATH="$PATH:$HOME/.cargo/bin"
export PATH

jobs="${USTA_TEST_JOBS:-1}"
case "$jobs" in
  '' | *[!0-9]* | 0) jobs=1 ;;
esac

command -v jq >/dev/null 2>&1 || {
  echo "run-tests: jq is required" >&2
  exit 1
}

room="$(mktemp -d "${TMPDIR:-/tmp}/usta-tests.XXXXXX")"
trap 'rm -rf "$room"' EXIT
: > "$room/cargo"
: > "$room/test"
seen_ddash=""
for arg in "$@"; do
  if [ -z "$seen_ddash" ] && [ "$arg" = -- ]; then
    seen_ddash=1
    continue
  fi
  if [ -z "$seen_ddash" ]; then
    printf '%s\n' "$arg" >> "$room/cargo"
  else
    printf '%s\n' "$arg" >> "$room/test"
  fi
done

only_compile=""
want_bins=1
want_docs=1
while IFS= read -r arg; do
  case "$arg" in
    --no-run) only_compile=1 ;;
    --doc) want_bins="" ;;
    --lib | --bins | --bin | --tests | --test | --examples | --example | --benches | --bench)
      [ -z "$want_bins" ] || want_docs=""
      ;;
  esac
done < "$room/cargo"

set --
while IFS= read -r arg; do
  set -- "$@" "$arg"
done < "$room/cargo"

already_built=""
case " $* " in
  *" --no-run "*) already_built=1 ;;
esac
if [ -n "$already_built" ]; then
  cargo test "$@" --message-format=json-render-diagnostics > "$room/json" 2> "$room/err" || {
    cat "$room/err"
    cat "$room/json"
    exit 1
  }
else
  cargo test "$@" --no-run --message-format=json-render-diagnostics > "$room/json" 2> "$room/err" || {
    cat "$room/err"
    cat "$room/json"
    exit 1
  }
fi
cat "$room/err" >&2

[ -z "$only_compile" ] || exit 0

failed=0

if [ -n "$want_bins" ]; then
  jq -r 'select(.reason == "compiler-artifact" and .profile.test == true and .executable != null) | [.executable, .manifest_path] | @tsv' "$room/json" |
    sort -u > "$room/built"

  running=0
  n=0
  tab="$(printf '\t')"
  : > "$room/pids"
  : > "$room/logs"

  reap_one() {
    oldest="$(sed -n '1p' "$room/pids")"
    log="$(sed -n '1p' "$room/logs")"
    sed '1d' "$room/pids" > "$room/pids.next"
    sed '1d' "$room/logs" > "$room/logs.next"
    mv "$room/pids.next" "$room/pids"
    mv "$room/logs.next" "$room/logs"
    if ! wait "$oldest"; then
      failed=1
    fi
    cat "$log"
    running=$((running - 1))
  }

  while IFS="$tab" read -r program manifest; do
    [ -n "$program" ] || continue
    while [ "$running" -ge "$jobs" ]; do
      reap_one
    done
    n=$((n + 1))
    log="$room/$n.log"
    folder="$(dirname "$manifest")"
    set --
    while IFS= read -r arg; do
      set -- "$@" "$arg"
    done < "$room/test"
    (
      cd "$folder" || exit 1
      "$program" "$@"
    ) > "$log" 2>&1 &
    echo $! >> "$room/pids"
    echo "$log" >> "$room/logs"
    running=$((running + 1))
  done < "$room/built"

  while [ "$running" -gt 0 ]; do
    reap_one
  done
fi

if [ -n "$want_docs" ]; then
  set --
  while IFS= read -r arg; do
    set -- "$@" "$arg"
  done < "$room/cargo"
  case " $(tr '\n' ' ' < "$room/cargo") " in
    *" --doc "*) ;;
    *) set -- "$@" --doc ;;
  esac
  set -- "$@" --
  while IFS= read -r arg; do
    set -- "$@" "$arg"
  done < "$room/test"
  if ! cargo test "$@"; then
    failed=1
  fi
fi

[ "$failed" -eq 0 ]
