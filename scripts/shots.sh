#!/bin/zsh
set -u
cd "$(dirname "$0")/.." || exit 1
usta="${1:?usage: shots.sh <ade-ui with driver> <folder>}"
out="${2:?}"
mkdir -p "$out"
out="$(cd "$out" && pwd)"
usta="$(cd "$(dirname "$usta")" && pwd)/$(basename "$usta")"
room="$(mktemp -d /tmp/usta-shots.XXXX)"
missing=0

take() {
  local name="$1" scene="$2" size="$3" tongue="$4" look="$5" steps="$6"
  local file="$out/$tongue/$look/$name-$size.png"
  local motion=reduced
  [[ "$name" != film-* ]] || motion=whole
  local stage=(--demo --scene "$scene")
  [ "$scene" = minute ] && stage=(--demo)
  local ground="$([ -z "$steps" ] || sed -n 's/^# ground //p' "$steps")"
  local around=()
  if [ -n "$ground" ]; then
    local place="$(cd "$(mktemp -d "$room/place.XXXX")" && pwd -P)"
    scripts/shots/ground/$ground.sh "$place"
    local kept="$(sed -n 's/^# prefs //p' "$steps")"
    [ -z "$kept" ] || print -r -- "$kept" > "$place/settings.json"
    stage=(--data "$place/usta.db")
    around=(HOME="$place/home" SHELL=/bin/zsh PATH="$place/home/.local/bin:/usr/bin:/bin:/usr/sbin:/sbin" USTA_HOST=0 USTA_NOT_COUNTED=1 USTA_DRIVER_FOLDER="$place/$ground")
  fi
  local tips=""
  [ -z "$steps" ] || ! grep -q '^# tips' "$steps" || tips=1
  local told="$([ -z "$steps" ] || sed -n 's/^# env //p' "$steps")"
  local first="$([ -z "$steps" ] || sed -n 's/^# first //p' "$steps")"
  local ground="$(mktemp -d "$room/ground.XXXX")"
  mkdir -p "${file:h}"
  if [ -n "$first" ]; then
    { print "wait 2500"; grep -v '^#' "scripts/shots/first/$first.txt"; print "quit" } > "$room/first.txt"
    TMPDIR="$ground" USTA_SCRIPT="$room/first.txt" GPUI_KIT_DRIVER="socket:$room/s" GPUI_KIT_DRIVER_SIZE="$size" \
      USTA_TONGUE="$tongue" USTA_LOOK="$look" USTA_MOTION="$motion" env ${=told} \
      perl -e 'alarm 120; exec @ARGV' "$usta" --demo $stage > "$room/told-first" 2>&1
  fi
  {
    print "wait 2500"
    [ -z "$ground" ] || grep -q '^# stays$' "$steps" || print "wait 6000\nclick id:home-start\nwait 3000"
    [ -z "$steps" ] || grep -v '^#' "$steps" | sed "s#@OUT@#${file%.png}#g"
    [ -n "$steps" ] && grep -q '^# points$' "$steps" || print "move 1 1"
    print "wait 1300"
    print "screenshot $file"
    print "quit"
  } > "$room/script.txt"
  TMPDIR="$ground" \
    USTA_SCRIPT="$room/script.txt" GPUI_KIT_DRIVER="socket:$room/s" GPUI_KIT_DRIVER_SIZE="$size" \
    USTA_TONGUE="$tongue" USTA_LOOK="$look" USTA_MOTION="$motion" USTA_TIPS="$tips" env ${=told} $around \
    perl -e 'alarm 120; exec @ARGV' "$usta" $stage > "$room/told" 2>&1
  if [ -s "$file" ]; then print "ok ${file#$out/}"; else
    print "none ${file#$out/}"; tail -5 "$room/told"; missing=$((missing + 1))
  fi
}

is_wanted() {
  local only="$(sed -n 's/^# only //p' "$1")"
  [ -z "$only" ] || [[ " $only " == *" $2 "* ]]
}

if [ -n "${PLAY:-}" ]; then
  for steps in ${=~PLAY}; do
    for tongue in ${=TONGUES:-en}; do
      for size in ${=SIZES:-1440x900}; do
        take "${steps:t:r}" "$(sed -n 's/^# scene //p' "$steps")" "$size" "$tongue" black "$steps"
      done
    done
  done
  exit $((missing > 0))
fi

for look in ${=LOOKS:-black}; do
  for tongue in ${=TONGUES:-en ru}; do
    for size in ${=SIZES:-1440x900 1000x700 880x640}; do
      for scene in ${=SCENES:-home chat chat-sent permission permission-edit permission-delete guard guard-server guard-text question plan team team-crowd preview drawings}; do
        take "$scene" "$scene" "$size" "$tongue" "$look" ""
      done
      for steps in scripts/shots/*.txt(N); do
        is_wanted "$steps" "$size-$tongue" || continue
        take "${steps:t:r}" "$(sed -n 's/^# scene //p' "$steps")" "$size" "$tongue" "$look" "$steps"
      done
    done
  done
done
[ "$missing" -eq 0 ]
