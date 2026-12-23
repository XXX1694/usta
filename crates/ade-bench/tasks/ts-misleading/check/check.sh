set -u
repo=$(pwd)
failed=0

node "$CHECK/limit.mjs" 30 node "$CHECK/rules.mjs" "$repo" || failed=1

if ! node "$CHECK/limit.mjs" 60 node --test > /dev/null 2>&1; then
  echo "node --test is not green"
  failed=1
fi

mkdir -p "$repo/hidden-before"
cp "$CHECK"/before/*.ts "$repo/hidden-before/"
if ! out=$(node "$CHECK/limit.mjs" 60 node --test "$repo"/hidden-before/*.test.ts 2>&1); then
  echo "old behaviour changed: a test of the starting repository fails"
  printf '%s\n' "$out" | grep '^✖' | sort -u | head -5
  failed=1
fi

exit $failed
