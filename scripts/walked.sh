#!/bin/sh
set -eu
commit="${1:?usage: walked.sh <commit>}"
gh run list --workflow person --commit "$commit" --status success --limit 20 --json databaseId,event --jq '.[] | select(.event == "push" or .event == "workflow_dispatch") | .databaseId' | head -n 1
