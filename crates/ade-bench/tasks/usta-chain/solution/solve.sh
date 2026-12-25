set -eu
for part in usta-points usta-frozen usta-proof usta-slot; do
  (cd "$part" && sh "$USTA/crates/ade-bench/tasks/$part/solution/solve.sh")
done
