#!/bin/sh
set -eu
tag="${1:?usage: upload.sh <tag> <image>}"
image="${2:?}"
notes="$(dirname "$image")/notes.md"
names="$(dirname "$image")/Usta-names.txt.gz"
went_out=
[ -s "$notes" ] || { echo "there is no notes.md beside the image" >&2; exit 1; }
[ "$(basename "$image")" = Usta.dmg ] || { echo "the download link needs the name Usta.dmg" >&2; exit 1; }

told="$(sh "$(dirname "$0")/tag.sh" "$tag")"
case "$told" in
  *published=true*)
    echo "$tag is published already"
    ;;
  *)
    case "$(gh release view "$tag" --json isDraft --jq .isDraft 2>/dev/null || true)" in
      false)
        echo "$tag is published already"
        ;;
      true)
        gh release upload "$tag" "$image" --clobber
        gh release edit "$tag" --draft=false --latest --verify-tag
        went_out=1
        ;;
      *)
        before="$(gh release view --json tagName --jq .tagName 2>/dev/null || true)"
        gh release create "$tag" "$image" --verify-tag --title "Usta ${tag#v}" --notes-file "$notes" --generate-notes ${before:+--notes-start-tag "$before"} --latest
        went_out=1
        ;;
    esac
    ;;
esac
if [ -n "$went_out" ] && [ -s "$names" ]; then
  gh release upload "$tag" "$names" --clobber || echo "the names of the functions of $tag were not uploaded" >&2
fi
sh "$(dirname "$0")/../usage/version.sh" "$tag" || echo "the version file for $tag was not uploaded" >&2
