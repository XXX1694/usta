#!/bin/sh
set -u
if [ "$#" -lt 6 ]; then
  echo "usage: log-decision.sh <logfile> <phase> <decision> <why> <evidence> <result>" >&2
  exit 2
fi
file="$1"
phase="$2"
decision="$3"
why="$4"
evidence="$5"
result="$6"
cell() {
  text="$(printf '%s' "$1" | tr '\t\n\r' '   ')"
  case "$text" in
    [=+\-@]*) text="'$text" ;;
  esac
  printf '%s' "$text"
}
ts="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
if [ ! -f "$file" ]; then
  printf 'ts\tphase\tdecision\twhy\tevidence\tresult\n' > "$file"
fi
printf '%s\t%s\t%s\t%s\t%s\t%s\n' \
  "$ts" "$(cell "$phase")" "$(cell "$decision")" "$(cell "$why")" "$(cell "$evidence")" "$(cell "$result")" \
  >> "$file"
