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

still_stands() {
    [ -s "$USTA_GATE/brought" ] || return 0
    here=$(git diff-index --cached --name-only -z "$(cat "$USTA_GATE/head")" |
        tr '\0' '\n' | LC_ALL=C sort | LC_ALL=C comm -12 "$USTA_GATE/brought" - | head -n 1)
    [ -n "$here" ]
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
