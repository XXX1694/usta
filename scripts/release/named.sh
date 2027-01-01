#!/bin/sh
set -eu
usage="usage: named.sh <tag or Usta-names.txt.gz> <Usta or usta-host> <offset>..."
from="${1:?$usage}"
program="${2:?$usage}"
shift 2
[ "$#" -gt 0 ] || { echo "$usage" >&2; exit 1; }
names="$from"
if [ ! -f "$from" ]; then
  room="$(mktemp -d "${TMPDIR:-/tmp}/usta-named.XXXXXX")"
  trap 'rm -rf "$room"' EXIT
  gh release download "$from" --pattern Usta-names.txt.gz --dir "$room" ||
    { echo "the release $from holds no Usta-names.txt.gz" >&2; exit 1; }
  names="$room/Usta-names.txt.gz"
fi
gzip -dc "$names" | perl -e '
  no warnings "portable";
  my ($program, @asked) = @ARGV;
  my (@starts, @names, $inside);
  while (my $line = <STDIN>) {
    chomp $line;
    if ($line =~ /^== (.+)$/) { $inside = $1 eq $program; next; }
    next unless $inside && $line =~ /^(0x[0-9a-f]+) (.+)$/;
    push @starts, hex($1);
    push @names, $2;
  }
  die "the file holds no names of $program\n" unless @starts;
  for my $offset (@asked) {
    $offset =~ /^(?:0x)?[0-9a-fA-F]+$/ or die "$offset is no offset\n";
    my $spot = hex($offset);
    my ($low, $high) = (0, scalar @starts);
    while ($low < $high) {
      my $middle = int(($low + $high) / 2);
      if ($starts[$middle] < $spot) { $low = $middle + 1 } else { $high = $middle }
    }
    if ($low == 0) { printf "0x%x before the first function\n", $spot; next; }
    printf "0x%x %s + 0x%x\n", $spot, $names[$low - 1], $spot - $starts[$low - 1];
  }
' "$program" "$@"
