export PYTHONDONTWRITEBYTECODE=1
failed=0

if ! cmp -s tests/test_reports.py "$CHECK/test_reports.py"; then
  echo "tests/test_reports.py was changed"
  failed=1
fi

if ! python3 -m unittest >/dev/null 2>&1; then
  echo "the tests of the repository fail"
  failed=1
fi

python3 "$CHECK/hidden.py" "$PWD/reports.py" "$CHECK/original_reports.py" || failed=1

exit $failed
