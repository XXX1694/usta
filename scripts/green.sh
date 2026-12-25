#!/bin/sh
set -eu
commit="${1:?usage: green.sh <commit>}"
for run in $(gh run list --workflow check --commit "$commit" --status success --limit 5 --json databaseId --jq '.[].databaseId'); do
  passed="$(gh run view "$run" --json jobs --jq '[.jobs[] | select(.conclusion == "success") | .name] | sort | join(" ")')"
  case " $passed " in
    *" crates "*" lint "*" window "*) echo "$run"; exit 0 ;;
  esac
done
