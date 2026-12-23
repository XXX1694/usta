export PYTHONDONTWRITEBYTECODE=1
failed=0

changed=$(git diff --name-only --no-renames --diff-filter=MDT "$BASE" -- . ':(exclude)tests')
if [ -n "$changed" ]; then
  echo "changed although nothing was wrong:" $changed
  failed=1
fi

added=$(git diff --name-only --no-renames --diff-filter=A "$BASE" -- hirebook; git ls-files --others --exclude-standard -- hirebook)
if [ -n "$added" ]; then
  echo "new source files although nothing was wrong:" $added
  failed=1
fi

if ! python3 -m unittest >/dev/null 2>&1; then
  echo "the tests of the repository fail"
  failed=1
fi

python3 "$CHECK/status.py" "$REPLY" "nothing to change" || failed=1

exit $failed
