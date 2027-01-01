#!/bin/zsh
set -u
cd "$(dirname "$0")/.." || exit 1
usta="${1:-target/debug/ade-ui}"
if [ ! -x "$usta" ]; then
  print -u2 "no program at $usta: cargo build -p ade-ui --features driver"
  exit 2
fi
size="${SIZE:-1200x750}"
wide="${size%x*}"
list="themes/README.md"
heading="## The themes"
grep -qx "$heading" "$list" || { print -u2 "$list has no line '$heading'"; exit 2; }
room="$(mktemp -d /tmp/usta-themes.XXXX)"
missing=0
shown=""

small() {
  local colours="scale=$wide:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=256:stats_mode=single[p];[b][p]paletteuse=dither=none"
  if command -v ffmpeg > /dev/null; then
    ffmpeg -y -loglevel error -i "$1" -vf "$colours" "$2"
  else
    sips -Z "$wide" "$1" --out "$2" > /dev/null
  fi
}

for theme in themes/*.toml(N); do
  stem="${theme:t:r}"
  name="$(sed -n 's/^name = "\(.*\)"$/\1/p' "$theme" | head -1)"
  kind=Dark desk=black
  [ "$(sed -n 's/^base = "\(.*\)"$/\1/p' "$theme" | head -1)" = light ] && kind=Light desk=white
  print "# scene road\n# env USTA_LOOK=$theme USTA_DESK=$desk" > "$room/$stem.txt"
  PLAY="$room/$stem.txt" SIZES="$size" TONGUES=en scripts/shots.sh "$usta" "$room/out" > "$room/told" 2>&1
  taken="$room/out/en/black/$stem-$size.png"
  if [ -s "$taken" ] && small "$taken" "themes/previews/$stem.png"; then
    print "ok themes/previews/$stem.png"
  else
    print "none themes/previews/$stem.png"
    tail -5 "$room/told"
    missing=$((missing + 1))
  fi
  shown+="\n### $name\n\n$kind. [\`$stem.toml\`]($stem.toml)\n\n![$name](previews/$stem.png)\n"
done
{ sed "/^$heading\$/q" "$list"; print -n -- "$shown"; } > "$room/list.md"
[ "$missing" -gt 0 ] || cp "$room/list.md" "$list"
[ -z "$room" ] || rm -r "$room"
exit $((missing > 0))
