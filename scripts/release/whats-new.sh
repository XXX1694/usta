#!/bin/sh
set -eu
version="${1:?usage: whats-new.sh <version> [tongues]}"
part="${2:-top}"
root="$(cd "$(dirname "$0")/../.." && pwd)"
most=7
room=1000
headline="$(awk -F '|' -v version="$version" '
  $1 == version { line = line (line == "" ? "" : " · ") $3 }
  END { print line }' "$root/scripts/release/headlines.txt")"

told_by() {
  [ -f "$1" ] || return 0
  LC_ALL=C awk -v version="$version" -v most="$most" -v room="$2" -v name="$(basename "$1")" '
  function fits(line) {
    taken += length(line) + 1
    return !room || taken <= room
  }
  /^## / {
    is_here = 0
    split($2, named, ",")
    if (named[1] == version || named[1] == version "-beta") is_here = 1
    section = ""
    next
  }
  !is_here { next }
  /^### / { section = substr($0, 5); next }
  /^- / {
    if (section == "") first[++firsts] = $0
    if (section == "Added" || section == "Changed" || section == "Fixed") later[++laters] = $0
    next
  }
  /^[^#]/ && section == "" && !firsts && fits($0) { print; print "" }
  END {
    if (firsts) for (i = 1; i <= firsts && i <= most; i++) point[++points] = first[i]
    else for (i = 1; i <= laters && i <= most; i++) point[++points] = later[i]
    for (i = 1; i <= points && fits(point[i]); i++) print point[i]
    if (i <= points) {
      left = points - i + 1
      printf "%s: %d of the %d points of %s do not fit into %d letters\n", name, left, points, version, room > "/dev/stderr"
    }
  }' "$1"
}

in_the_tongue() {
  lines="$(told_by "$root/CHANGELOG.$1.md" 0)"
  if [ -z "$lines" ]; then
    echo "CHANGELOG.$1.md says nothing about $version" >&2
    return 0
  fi
  printf '<details><summary>%s</summary>\n\n' "$2"
  printf '%s\n' "$lines" | sed 's/^[[:space:]]*[-*] /+ /'
  printf '\n</details>\n\n'
}

lines="$(told_by "$root/CHANGELOG.md" "$room")"
if [ -z "$lines" ]; then
  echo "CHANGELOG.md says nothing about $version" >&2
  exit 0
fi
if [ "$part" = tongues ]; then
  in_the_tongue ru "По-русски"
  in_the_tongue kk "Қазақша"
  exit 0
fi
[ -z "$headline" ] || printf '## %s\n\n' "$headline"
printf '%s\n\n' "$lines"
echo "Everything that changed is in the [changelog](https://github.com/XXX1694/usta/blob/beta/CHANGELOG.md)."
echo
echo "## Install"
echo
