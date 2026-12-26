# Files of the project

The tree of files stands at the foot of the sidebar, with what git says of them and where an agent reads or edits right now.

## Sub-features

- `files-tree`: folders by the arrows, a file by a click.
- `files-filter`: letters narrow the tree.
- `files-new`: new files and folders, named in their place.
- `files-rename`: a new name, a move by hand, with an undo.
- `files-trash`: into the Trash and back.
- `files-live`: shows where an agent is at work.

## How to get to it (user POV)

- `Files` at the foot of the sidebar, `Files` in the palette, `New file` in the palette.

## Driving it with the driver

Preconditions:

- Scene `chat`. For real deeds a folder of one's own making with `--data`.

Steps:

- **Unfold.** `click id:floor-files`. The tree `id:files-list` has the keyboard.
- **Filter.** `type theme`. Only rows with the word stay, `key escape` brings all back.

## Gotchas

- Ignored files are hidden until `Search ignored files too`.
- A delete goes to the Trash of macOS. A run leaves files there.
