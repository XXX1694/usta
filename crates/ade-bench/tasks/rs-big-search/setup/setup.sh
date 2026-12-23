set -eu
git -C "$USTA" archive 798ee1d crates | tar -x
find crates -type f ! -path 'crates/*/src/*' -delete
find crates -type d -empty -delete
