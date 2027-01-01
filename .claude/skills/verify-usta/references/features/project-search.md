# Search and replace in the project

Finds a word in every file, shows every place before it changes, and takes the whole replacement back with one undo.

## Sub-features

- `hunt-find`: lists the places as they come.
- `hunt-replace`: replaces in many files, with one undo.
- `hunt-choose`: leaves out a place or a file.
- `hunt-narrow`: case, whole words, an expression, `Only in` and `Except`.

## How to get to it (user POV)

- `cmd-shift-f`, `Find in the project` in the palette.

## Driving it with the driver

One picture: `scripts/play.sh feature project-search`.

Preconditions:

- A real folder with `--data`.

Steps:

- **Find.** `key cmd-shift-f`, `type total`. `id:hunt-count` says how many, `id:hunt-list` shows the lines.
- **Replace.** `click id:hunt-swap`, type into `id:hunt-instead`, `click id:hunt-replace`. A toast offers `Undo`.

## Gotchas

- A file with unsaved text is not written over. It is named.
