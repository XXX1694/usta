set -eu
for part in usta-points usta-frozen usta-proof usta-slot; do
  task="$USTA/crates/ade-bench/tasks/$part"
  cp -R "$task/repo" "$part"
  (cd "$part" && SETUP="$task/setup" sh "$task/setup/setup.sh")
done
