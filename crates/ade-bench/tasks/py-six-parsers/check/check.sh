export PYTHONDONTWRITEBYTECODE=1
failed=0

changed=$(git diff --name-only --no-renames "$BASE" -- docs textforms/common.py tests/test_common.py)
if [ -n "$changed" ]; then
  echo "changed although it should stay as it is:" $changed
  failed=1
fi

if ! python3 -m unittest >/dev/null 2>&1; then
  echo "the tests of the repository fail"
  failed=1
fi

python3 "$CHECK/hidden.py" "$PWD" "$CHECK/hidden" || failed=1

exit $failed
