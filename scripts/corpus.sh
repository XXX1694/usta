#!/usr/bin/env bash
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
into="${1:?usage: corpus.sh <folder>}"
mkdir -p "$into"
while read -r name sha; do
  folder="$into/${name/\//--}"
  [ -f "$folder/.git/files" ] && continue
  git init -q "$folder"
  git -C "$folder" fetch -q --depth 1 --filter=blob:none "https://github.com/$name" "$sha"
  git -C "$folder" remote add origin "https://github.com/$name"
  git -C "$folder" config remote.origin.promisor true
  git -C "$folder" config remote.origin.partialclonefilter blob:none
  git -C "$folder" sparse-checkout set --no-cone \
    'CLAUDE.md' 'AGENTS.md' '/.claude/' '!/.claude/skills/' 'package.json' '.gitignore' \
    '/Makefile' '/makefile' '/GNUmakefile' '/justfile' '/Justfile' '/.justfile' \
    '/package-lock.json' '/npm-shrinkwrap.json' '/pnpm-lock.yaml' '/yarn.lock' '/bun.lock' '/bun.lockb'
  git -C "$folder" checkout -q "$sha"
  git -C "$folder" ls-tree -r --name-only "$sha" > "$folder/.git/files"
  echo "$name $(wc -l < "$folder/.git/files")"
done < "$here/crates/ade-project/tests/corpus/files.txt"
