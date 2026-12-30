#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
name="${1:-}"
if [ -z "$name" ]; then
  name="$(git rev-parse --abbrev-ref HEAD | tr '/:' '--')"
fi
case "$name" in
  super/*) branch="$name" ;;
  *) branch="super/ci-$name" ;;
esac
case "$branch" in
  super/release-*)
    echo "usage: mac-check.sh [name]  # pushes HEAD to super/ci-<name>, not super/release-*" >&2
    exit 2
    ;;
esac

head="$(git rev-parse HEAD)"
git push origin "$head:refs/heads/$branch"

wait_run() {
  workflow="$1"
  run=""
  n=0
  while [ -z "$run" ] && [ "$n" -lt 30 ]; do
    run="$(gh run list --workflow "$workflow" --branch "$branch" --commit "$head" --limit 1 --json databaseId --jq '.[0].databaseId // empty')"
    n=$((n + 1))
    [ -n "$run" ] || sleep 5
  done
  [ -n "$run" ] || {
    echo "error: $workflow did not start for $head on $branch" >&2
    exit 1
  }
  echo "$workflow $run https://github.com/${GH_REPO:-XXX1694/usta}/actions/runs/$run"
  gh run watch "$run" --exit-status
  gh run view "$run" --json jobs --jq '.jobs[] | select(.conclusion != "skipped") | "\(.name)\t\(.conclusion)\t\(.startedAt)\t\(.completedAt)"'
}

failed=0
wait_run compile.yml || failed=1
wait_run check.yml || failed=1
git push origin --delete "$branch" || true
[ "$failed" -eq 0 ]
