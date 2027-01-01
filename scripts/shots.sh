#!/bin/sh
set -u
cd "$(dirname "$0")/.." || exit 1
usta="${1:?usage: shots.sh <ade-ui with driver> <folder>}"
out="${2:?}"
missing=0

take() {
  kind="$1" what="$2" name="$3" size="$4" tongue="$5" look="$6"
  file="$tongue/$look/$name-$size.png"
  if ./scripts/play.sh "$kind" "$what" --program "$usta" --out "$out" \
    --size "$size" --tongue "$tongue" --look "$look" > /dev/null; then
    echo "ok $file"
  else
    echo "none $file"
    missing=$((missing + 1))
  fi
}

named() { basename "$1" .txt; }

is_wanted() {
  only="$(sed -n 's/^# only //p' "$1")"
  case " $only " in "  " | *" $2 "*) return 0 ;; esac
  return 1
}

if [ -n "${PLAY:-}" ]; then
  for steps in $PLAY; do
    for tongue in ${TONGUES:-en}; do
      for size in ${SIZES:-1440x900}; do
        take steps "$steps" "$(named "$steps")" "$size" "$tongue" black
      done
    done
  done
  exit $((missing > 0))
fi

for look in ${LOOKS:-black}; do
  for tongue in ${TONGUES:-en ru}; do
    for size in ${SIZES:-1440x900 1000x700 880x640}; do
      for scene in ${SCENES:-home chat chat-sent permission permission-edit permission-delete guard guard-server guard-text question plan team team-crowd preview drawings}; do
        take scene "$scene" "$scene" "$size" "$tongue" "$look"
      done
      for steps in scripts/shots/*.txt; do
        [ -f "$steps" ] || continue
        is_wanted "$steps" "$size-$tongue" || continue
        take steps "$steps" "$(named "$steps")" "$size" "$tongue" "$look"
      done
    done
  done
done
[ "$missing" -eq 0 ]
