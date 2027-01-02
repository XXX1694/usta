# Vim keys

The editor understands Vim: commands, insert, visual, motions, objects, counts, registers, the dot, search and the commands after a colon.

## Sub-features

- `vim-on`: a switch in Settings, off by default.
- `vim-commands`: does what Vim did with the same text.
- `vim-mode`: the bar says the mode.

## How to get to it (user POV)

- `Settings` > `Editor` > `Vim keys`.

## Driving it with the driver

One picture: `scripts/play.sh feature vim-keys`.

Preconditions:

- A real file open in the editor.

Steps:

- **Switch.** `click id:settings-vim`, go to the code, `type dd`. The line is gone and `id:code-vim` says `Vim: normal`.

## Gotchas

- Marks and macros are not there.
- The shortcuts with `cmd` stay as they are.
