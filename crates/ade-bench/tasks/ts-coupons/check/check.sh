set -u
repo=$(pwd)
failed=0

node "$CHECK/limit.mjs" 30 node "$CHECK/rules.mjs" "$repo" || failed=1

if ! out=$(node "$CHECK/limit.mjs" 60 node --test --test-reporter=tap 2>&1); then
  echo "node --test is not green"
  failed=1
fi
count=$(printf '%s\n' "$out" | sed -n 's/^# tests \([0-9][0-9]*\)$/\1/p' | tail -1)
if [ "${count:-0}" -le 18 ]; then
  echo "no tests were added for the coupons"
  failed=1
fi

mkdir -p "$repo/hidden-before"
cp "$CHECK"/before/*.test.ts "$repo/hidden-before/"
if ! out=$(node "$CHECK/limit.mjs" 60 node --test "$repo"/hidden-before/*.test.ts 2>&1); then
  echo "old behaviour changed: a test of the starting repository fails"
  printf '%s\n' "$out" | grep '^✖' | sort -u | head -5
  failed=1
fi

exit $failed
