set -eu
from=$1 bridge=$2 to=$3 theirs=$4 new=$5 outside=$6
lock=$(git rev-parse --git-path index.lock)
index=$(git rev-parse --git-path index)
draft="$index.usta"

tries=0
until (set -C && : >"$lock") 2>/dev/null; do
    tries=$((tries + 1))
    [ "$tries" -lt 100 ] || exit 75
    sleep 0.05
done
trap 'rm -f "$lock" "$draft" "$draft.lock"' EXIT
rm -f "$draft.lock"

if [ -n "$theirs" ] && [ "$(git rev-parse --quiet --verify MERGE_HEAD)" != "$theirs" ]; then
    exit 1
fi
cp -p "$index" "$draft"
export GIT_INDEX_FILE="$draft"
[ "$(git write-tree)" = "$from" ] || exit 1
git update-index -q --refresh || true
git read-tree -n -m -u --no-recurse-submodules "$from" "$bridge" || exit 1
git read-tree -m -u --no-recurse-submodules "$from" "$bridge"
git read-tree -m --no-recurse-submodules "$bridge" "$to"
git update-index -z --skip-worktree --stdin <"$outside"
git checkout-index -q -z --stdin <"$new" || true
git update-index -q --refresh || true
unset GIT_INDEX_FILE
[ -z "$theirs" ] || git merge --quit
mv -f "$draft" "$lock"
mv -f "$lock" "$index"
trap - EXIT
