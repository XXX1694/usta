#!/bin/sh
set -eu
commit="${1:?usage: walked.sh <commit>}"
gh run list --workflow person --commit "$commit" --status success --limit 1 --json databaseId --jq '.[].databaseId'
