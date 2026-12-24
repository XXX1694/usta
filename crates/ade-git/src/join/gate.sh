#!/bin/sh
name=${0##*/}
own="$USTA_HOOKS/$name"
if [ "$name" != reference-transaction ]; then
    exec "$own" "$@"
fi

moves=$(cat)

tell_the_project() {
    [ ! -x "$own" ] || printf '%s\n' "$moves" | "$own" "$@"
}

is_this_merge() {
    printf '%s\n' "$moves" | while read -r old new ref; do
        [ "$old" = "$(cat "$USTA_GATE/head")" ] || continue
        case $ref in HEAD | refs/heads/*) ;; *) continue ;; esac
        theirs=$(cat "$USTA_GATE/theirs")
        if [ "$new" = "$theirs" ] || [ "$(git rev-parse --quiet --verify "$new^2")" = "$theirs" ]; then
            echo yes
        fi
    done
}

takes_the_lock() {
    tries=0
    until (set -C && : >"$lock") 2>/dev/null; do
        tries=$((tries + 1))
        [ "$tries" -lt 100 ] || return 1
        sleep 0.05
    done
    : >"$USTA_GATE/held"
}

lets_go() {
    [ ! -e "$USTA_GATE/held" ] || rm -f "$lock" "$USTA_GATE/held"
}

among() {
    tr '\0' '\n' | LC_ALL=C sort | LC_ALL=C comm -12 "$USTA_GATE/$1" -
}

stands_in_the_index() {
    [ ! -s "$USTA_GATE/brought" ] ||
        [ -n "$(git diff-index --cached --name-only -z "$head" | among brought | head -n 1)" ]
}

stands_in_the_folder() {
    written=$(wc -l <"$USTA_GATE/written")
    [ "$written" -gt 0 ] || return 0
    touched=$(git diff-files --name-only -z | among written | wc -l)
    [ "$touched" -eq "$written" ] || return 0
    draft="$USTA_GATE/index"
    cp -p "$(git rev-parse --git-path index)" "$draft"
    differs=$(
        export GIT_INDEX_FILE="$draft"
        git read-tree -i -m "$(git write-tree)" "$head"
        git update-index -q --refresh >/dev/null
        git diff-files --name-only -z | among written | head -n 1
    )
    rm -f "$draft"
    [ -n "$differs" ]
}

still_stands() {
    head=$(cat "$USTA_GATE/head")
    stands_in_the_index && stands_in_the_folder
}

case $1 in
prepared)
    tell_the_project "$@" || exit
    [ -n "$(is_this_merge)" ] || exit 0
    lock=$(git rev-parse --git-path index.lock)
    if takes_the_lock && still_stands; then
        exit 0
    fi
    lets_go
    : >"$USTA_GATE/refused"
    exit 1
    ;;
committed | aborted)
    lock=$(git rev-parse --git-path index.lock)
    [ -z "$(is_this_merge)" ] || lets_go
    tell_the_project "$@"
    ;;
*)
    tell_the_project "$@"
    ;;
esac
