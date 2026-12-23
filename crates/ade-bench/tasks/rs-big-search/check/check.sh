python3 "$CHECK/check.py" || exit 1
changed="$(git status --porcelain --untracked-files=all | grep -v -e ' ANSWER.json$' -e ' \.claude/' || true)"
[ -z "$changed" ] || { echo "other files changed: $changed"; exit 1; }
