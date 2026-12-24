#!/bin/sh
set -eu
tag="${1:?usage: build-of.sh <tag>}"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$(dirname "$0")/../../Cargo.toml" | head -n 1)"
build="${tag#"v$version-beta."}"
case "$build" in
  "$tag" | "" | 0* | *[!0-9]*)
    echo "$tag is not published: it is not v$version-beta.<number>" >&2
    exit 1
    ;;
esac
echo "$build"
