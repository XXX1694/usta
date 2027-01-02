# Files of the project

The tree of files is a tab of the right island, with what git says of them and where an agent reads or edits right now.

## Sub-features

- `files-tree`: folders by the arrows, a file by a click.
- `files-filter`: letters narrow the tree. The letter of a changed file (`M`, `A`, `D`, `R`, `!`) says its word in a hint.
- `files-new`: new files and folders, named in their place.
- `files-rename`: a new name, a move by hand, with an undo.
- `files-trash`: into the Trash and back.
- `files-live`: shows where an agent is at work.
- `files-place`: on Home and on the page of a project the tree is the folder of the project, in a session it is the copy the session works in; over the text of a file from a copy stands which worktree it is.
- `files-gone`: when the folder of the project is gone, the tab says so as `Commits` does, with `Find the folder…`, and the plus for a new file is not there.

## How to get to it (user POV)

- The tab `Files` of the right island, `Files` at the foot of the list of projects, `Files` in the palette, `New file` in the palette. Each brings the island on that tab and gives the tree the keyboard.

## Driving it with the driver

One picture: `scripts/play.sh feature files`.

Preconditions:

- Scene `chat`. For real deeds a folder of one's own making with `--data`.

Steps:

- **Unfold.** `click id:strip-projects`, `click id:projects-files`. The right island shows `id:floor-files` and the tree `id:files-list`.
- **Filter.** `type theme`. Only rows with the word stay, `key escape` brings all back.

## Gotchas

- Ignored files are hidden until `Search ignored files too`.
- A delete goes to the Trash of macOS. A run leaves files there.
