set -u
failed=0

node "$CHECK/page.mjs" "$(pwd)" || failed=1

if ! node "$CHECK/limit.mjs" 60 node --test > /dev/null 2>&1; then
  echo "node --test is not green"
  failed=1
fi

exit $failed
