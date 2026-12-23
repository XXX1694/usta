export PYTHONDONTWRITEBYTECODE=1
python3 "$CHECK/compare.py" ANSWER.json "$CHECK/expected.json"
