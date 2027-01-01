#!/bin/sh
set -eu
app="${1:?usage: names.sh <Usta.app> <Usta-names.txt.gz>}"
kept="${2:?usage: names.sh <Usta.app> <Usta-names.txt.gz>}"
least=1000
room="$(mktemp -d "${TMPDIR:-/tmp}/usta-names.XXXXXX")"
trap 'rm -rf "$room"' EXIT
refuse() { echo "the names of the functions stay in $(basename "$app"): $1" >&2; exit 1; }

for program in Usta usta-host; do
  file="$app/Contents/MacOS/$program"
  [ -f "$file" ] || refuse "there is no $program"
  echo "== $program"
  nm -n -C --defined-only "$file" > "$room/$program.all"
  perl -ne '
    no warnings "portable";
    next unless /^([0-9a-f]+) [tT] (.+)$/;
    my ($at, $name) = (hex($1), $2);
    $start = $at if $name =~ /^_+mh_execute_header$/;
    next unless defined $start;
    printf "0x%x %s\n", $at - $start, $name;
  ' "$room/$program.all" > "$room/$program.names"
  head -n 1 "$room/$program.names" | grep -Eqx '0x0 _+mh_execute_header' || refuse "the start of $program was not found"
  found="$(wc -l < "$room/$program.names" | tr -d ' ')"
  [ "$found" -ge "$least" ] || refuse "$program holds $found of them, it was stripped before or is no program of Usta"
  cat "$room/$program.names"
done > "$room/names.txt"

gzip -9 -n < "$room/names.txt" > "$room/names.txt.gz"
mkdir -p "$(dirname "$kept")"
mv "$room/names.txt.gz" "$kept"
for program in Usta usta-host; do
  file="$app/Contents/MacOS/$program"
  strip "$file" 2> "$room/said" || { cat "$room/said" >&2; refuse "strip gave up on $program"; }
done
echo "$kept"
