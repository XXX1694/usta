#!/bin/sh
set -eu
version="${1:?usage: whats-new.sh <version>}"
root="$(cd "$(dirname "$0")/../.." && pwd)"
most=7
headline="$(awk -F '|' -v version="$version" '
  $1 == version { line = line (line == "" ? "" : " · ") $3 }
  END { print line }' "$root/scripts/release/headlines.txt")"

told_by() {
  [ -f "$1" ] || return 0
  awk -v version="$version" -v most="$most" '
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
  /^[^#]/ && section == "" && !firsts { print; print "" }
  END {
    if (firsts) for (i = 1; i <= firsts && i <= most; i++) print first[i]
    else for (i = 1; i <= laters && i <= most; i++) print later[i]
  }' "$1"
}

in_the_tongue() {
  lines="$(told_by "$root/CHANGELOG.$1.md")"
  if [ -z "$lines" ]; then
    echo "CHANGELOG.$1.md says nothing about $version" >&2
    return 0
  fi
  printf '<details><summary>%s</summary>\n\n' "$2"
  printf '%s\n' "$lines" | sed 's/^- /+ /'
  printf '\n</details>\n\n'
}

lines="$(told_by "$root/CHANGELOG.md")"
if [ -z "$lines" ]; then
  echo "CHANGELOG.md says nothing about $version" >&2
  exit 0
fi
[ -z "$headline" ] || printf '## %s\n\n' "$headline"
printf '%s\n\n' "$lines"
in_the_tongue ru "По-русски"
in_the_tongue kk "Қазақша"
echo "Everything that changed is in the [changelog](https://github.com/XXX1694/usta/blob/beta/CHANGELOG.md)."
echo
echo "## Install"
echo
