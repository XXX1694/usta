#!/bin/zsh
set -u
cd "$(dirname "$0")/.." || exit 1
usta="${1:?usage: films.sh <ade-ui with driver> <folder>}"
out="${2:?}"
command -v ffmpeg > /dev/null || { print -u2 "a film needs ffmpeg"; exit 2; }
mkdir -p "$out"
out="$(cd "$out" && pwd)"
usta="$(cd "$(dirname "$usta")" && pwd)/$(basename "$usta")"
room="$(mktemp -d /tmp/usta-films.XXXX)"
size="${SIZE:-1440x900}"
fade=0.4
missing=0

typeset -A task
task[en]="Cover the refunds with tests"
task[ru]="Покрыть возвраты тестами"
task[kk]="Қайтарымдарды тесттермен қамту"

part() {
  local steps="$1" tongue="$2" file="$3"
  local scene="$(sed -n 's/^# scene //p' "$steps")"
  local ground="$(mktemp -d "$room/ground.XXXX")"
  {
    print "wait 2500"
    grep -v '^#' "$steps" | sed -e "s#@OUT@#$file#g" -e "s#@TASK@#${task[$tongue]}#g"
    print "quit"
  } > "$room/script.txt"
  TMPDIR="$ground" \
    USTA_SCRIPT="$room/script.txt" GPUI_KIT_DRIVER="socket:$room/s" GPUI_KIT_DRIVER_SIZE="$size" \
    USTA_TONGUE="$tongue" USTA_LOOK=black USTA_MOTION=whole USTA_DESK=black \
    perl -e 'alarm 300; exec @ARGV' "$usta" --demo --scene "$scene" > "$room/told" 2>&1
  [ -s "$file" ]
}

joined() {
  local file="$1" first="$2" second="${3:-}"
  if [ -z "$second" ]; then
    cp "$first" "$file"
    return
  fi
  local long="$(ffprobe -v error -show_entries format=duration -of csv=p=0 "$first")"
  ffmpeg -y -loglevel error -i "$first" -i "$second" \
    -filter_complex "[0:v][1:v]xfade=transition=fade:duration=$fade:offset=$((long - fade)),format=yuv420p" \
    -c:v libx264 -crf 14 -movflags +faststart "$file"
}

for tongue in ${=TONGUES:-en ru kk}; do
  mkdir -p "$out/$tongue"
  for film in ${=FILMS:-night preview merge}; do
    parts=()
    for steps in scripts/shots/film-$film.txt(N) scripts/shots/film-$film-<->.txt(N); do
      file="$room/$tongue-${steps:t:r}.mp4"
      if part "$steps" "$tongue" "$file"; then
        parts+=("$file")
      else
        print "none $tongue/$film.mp4: ${steps:t}"
        tail -5 "$room/told"
        missing=$((missing + 1))
      fi
    done
    [ ${#parts} -gt 0 ] && joined "$out/$tongue/$film.mp4" $parts && print "ok $tongue/$film.mp4"
  done
done
[ -z "$room" ] || rm -r "$room"
exit $((missing > 0))
