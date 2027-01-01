#!/bin/sh
set -eu
repository="${GITHUB_REPOSITORY:?}"
here="$(cd "$(dirname "$0")" && pwd)"
room="$(mktemp -d)"
page="$room/page"
branch=stats
bot="github-actions[bot]"

python3 "$here/test_page.py"
gh api --paginate "repos/$repository/releases?per_page=100" \
  --jq '.[] | select(.draft | not) | .tag_name as $tag | .assets[] | [$tag, .name, .download_count] | @tsv' > "$room/counts"
if gh api "repos/$repository" --jq '["repository", "stars", .stargazers_count] | @tsv' > "$room/stars"; then
  cat "$room/stars" >> "$room/counts"
else
  echo "the stars were not told this hour, the rest goes on"
fi
if ! grep -q '^usage	' "$room/counts"; then
  echo "there is no release named usage, so there is nothing to count yet"
  exit 0
fi

gh auth setup-git
git init --quiet --initial-branch "$branch" "$page"
cd "$page"
git remote add origin "https://github.com/$repository.git"
found=0
git ls-remote --quiet --exit-code origin "refs/heads/$branch" > /dev/null || found=$?
case "$found" in
  0) git fetch --quiet --depth 1 origin "$branch" && git reset --quiet --hard FETCH_HEAD ;;
  2) echo "the branch $branch begins" ;;
  *) exit "$found" ;;
esac

python3 "$here/page.py" "$page" "$repository" < "$room/counts"
git add --all
if git diff --cached --quiet; then
  echo "nothing changed"
  exit 0
fi
git -c "user.name=$bot" -c "user.email=41898282+$bot@users.noreply.github.com" \
  commit --quiet --message "The numbers of $(date -u +%Y-%m-%dT%H:%MZ)"
git push --quiet origin "HEAD:refs/heads/$branch"
