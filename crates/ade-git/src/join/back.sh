set -eu
from=$1 bridge=$2 to=$3 theirs=$4 new=$5 outside=$6 brought=$7 mark=$8 since=$9
lock=$(git rev-parse --git-path index.lock)
index=$(git rev-parse --git-path index)
draft="$index.usta"

tries=0
trap 'rm -f "$draft" "$draft.lock"; [ ! "$lock" -ef "$mark" ] || rm -f "$lock"' EXIT
until ln "$mark" "$lock" 2>/dev/null; do
    tries=$((tries + 1))
    [ "$tries" -lt 100 ] || exit 75
    sleep 0.05
done
rm -f "$draft.lock"

if [ -n "$since" ] && [ -n "$(git rev-parse --quiet --verify MERGE_HEAD)" ] &&
    tail -c +"$((since + 1))" "$(git rev-parse --git-path logs/HEAD)" 2>/dev/null |
    grep -q "$(printf '\treset: ')"; then
    exit 1
fi
if [ -n "$theirs" ] && [ "$(git rev-parse --quiet --verify MERGE_HEAD)" != "$theirs" ]; then
    exit 1
fi
cp -p "$index" "$draft"
export GIT_INDEX_FILE="$draft"
[ "$(git write-tree)" = "$from" ] || exit 1
git update-index -q --refresh || true
if git read-tree -n -m -u --no-recurse-submodules "$from" "$bridge" 2>/dev/null; then
    git read-tree -m -u --no-recurse-submodules "$from" "$bridge"
    git read-tree -i -m "$bridge" "$to"
    git update-index -z --skip-worktree --stdin <"$outside"
    git checkout-index -q -z --stdin <"$new" || true
    git update-index -q --refresh || true
else
    git read-tree -i -m "$from" "$to"
    git update-index -q --refresh || true
    left=$(git diff-files --name-only -z | tr '\0' '\n' | LC_ALL=C sort |
        LC_ALL=C comm -12 "$brought" - | head -n 1)
    [ -z "$left" ] || exit 1
fi
unset GIT_INDEX_FILE
[ -z "$theirs" ] || git merge --quit
mv -f "$draft" "$index"
