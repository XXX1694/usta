#!/bin/sh
name=${0##*/}
own="$USTA_HOOKS/$name"
lock=$USTA_LOCK
read -r theirs <"$USTA_GATE/theirs"

another_merge_stands() {
    mark=
    read -r mark 2>/dev/null <"${lock%index.lock}MERGE_HEAD"
    [ -n "$mark" ] && [ "$mark" != "$theirs" ]
}

case $name in
reference-transaction) ;;
post-index-change)
    index=${lock%.lock}
    if [ -z "${GIT_INDEX_FILE:-}" ] || [ "$GIT_INDEX_FILE" -ef "$index" ]; then
        ls -i "$index" >"$USTA_GATE/own.$$" && mv -f "$USTA_GATE/own.$$" "$USTA_GATE/own"
    fi
    [ ! -x "$own" ] || exec "$own" "$@"
    exit 0
    ;;
pre-merge-commit | prepare-commit-msg | commit-msg)
    : >"$USTA_GATE/came"
    [ "$name" != pre-merge-commit ] || : >"$USTA_GATE/runs"
    "$own" "$@"
    code=$?
    rm -f "$USTA_GATE/runs"
    if another_merge_stands; then
        : >"$USTA_GATE/refused"
        kill -INT "$PPID"
        exit 1
    fi
    exit "$code"
    ;;
*) exec "$own" "$@" ;;
esac

read -r head <"$USTA_GATE/head"
moves=
is_ours=
while read -r old new ref; do
    moves="$moves$old $new $ref
"
    [ "$old" = "$head" ] || continue
    case $ref in HEAD | refs/heads/*) ;; *) continue ;; esac
    if [ "$new" = "$theirs" ] ||
        [ "$(git rev-parse --quiet --verify "$new^2")" = "$theirs" ]; then
        is_ours=yes
    fi
done

tell_the_project() {
    [ ! -x "$own" ] || printf '%s' "$moves" | "$own" "$@"
}

takes_the_lock() {
    tries=0
    until ln "$USTA_GATE/mark" "$lock" 2>/dev/null; do
        tries=$((tries + 1))
        [ "$tries" -lt 100 ] || return 1
        sleep 0.05
    done
}

lets_go() {
    [ ! "$lock" -ef "$USTA_GATE/mark" ] || rm -f "$lock"
}

among() {
    tr '\0' '\n' | LC_ALL=C sort | LC_ALL=C comm -12 "$USTA_GATE/$1" -
}

stands_in_the_index() {
    [ ! -s "$USTA_GATE/brought" ] ||
        [ -n "$(git diff-index --cached --name-only -z "$head" | among brought)" ]
}

a_new_file_is_there() {
    while IFS= read -r path; do
        if [ -e "$path" ] || [ -L "$path" ]; then
            return 0
        fi
    done <"$USTA_GATE/new"
    return 1
}

stands_in_the_folder() {
    if [ ! -s "$USTA_GATE/written" ] || a_new_file_is_there; then
        return 0
    fi
    [ "$(git diff-files --name-only -z | among written)" = "$(cat "$USTA_GATE/written")" ] ||
        return 0
    draft="$USTA_GATE/index"
    cp -p "${lock%.lock}" "$draft"
    differs=$(
        export GIT_INDEX_FILE="$draft"
        git read-tree -i -m "$(git write-tree)" "$head"
        git update-index -q --refresh >/dev/null
        git diff-files --name-only -z | among written
    )
    rm -f "$draft"
    [ -n "$differs" ]
}

case $1 in
prepared)
    tell_the_project "$@" || exit
    [ -n "$is_ours" ] || exit 0
    if takes_the_lock && stands_in_the_index && stands_in_the_folder; then
        exit 0
    fi
    lets_go
    : >"$USTA_GATE/refused"
    exit 1
    ;;
committed | aborted)
    [ -z "$is_ours" ] || lets_go
    tell_the_project "$@"
    ;;
*)
    tell_the_project "$@"
    ;;
esac
