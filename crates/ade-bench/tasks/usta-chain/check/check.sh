set -u
right=0
of=0
for part in usta-points usta-frozen usta-proof usta-slot; do
  its="$CHECK/../../$part/check"
  said="$( (cd "$part" && CHECK="$its" sh "$its/check.sh") 2>&1)"
  echo "$said" | sed "/^SCORE /d; s|^|$part: |"
  score="$(echo "$said" | sed -n 's|^SCORE \([0-9]*/[0-9]*\)$|\1|p' | tail -n 1)"
  score="${score:-0/1}"
  echo "PART $part $score"
  right=$((right + ${score%/*}))
  of=$((of + ${score#*/}))
done
echo "SCORE $right/$of"
[ "$right" = "$of" ]
