#!/bin/sh
set -eu
tag="${1:?usage: upload.sh <tag> <image>}"
image="${2:?}"
notes="$(dirname "$image")/notes.md"
[ -s "$notes" ] || { echo "there is no notes.md beside the image" >&2; exit 1; }
[ "$(basename "$image")" = Usta.dmg ] || { echo "the download link needs the name Usta.dmg" >&2; exit 1; }

in_other_tongues() {
  sh "$(dirname "$0")/tongues.sh" "$tag" || echo "the page of $tag stays without Russian and Kazakh" >&2
}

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
        in_other_tongues
        ;;
      *)
        before="$(gh release view --json tagName --jq .tagName 2>/dev/null || true)"
        gh release create "$tag" "$image" --verify-tag --title "Usta ${tag#v}" --notes-file "$notes" --generate-notes ${before:+--notes-start-tag "$before"} --latest
        in_other_tongues
        ;;
    esac
    ;;
esac
sh "$(dirname "$0")/../usage/version.sh" "$tag" || echo "the version file for $tag was not uploaded" >&2
