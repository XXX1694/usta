# Shortcuts

Every command with a key can get another one, and the whole window can be used without a mouse.

## Sub-features

- `keys-list`: the list in Settings is searched by name or by keys.
- `keys-record`: a click on the keys records new ones.
- `keys-taken`: keys of another command move only after a yes.
- `keys-refused`: refuses what macOS, a terminal or a text field needs.
- `keys-no-mouse`: every control has a name for the screen reader and is reached by the keyboard.

## How to get to it (user POV)

- `Settings` > `Shortcuts`.
- `docs/KEYS.md` is the printed list.

## Driving it with the driver

One picture: `scripts/play.sh feature shortcuts`.

Preconditions:

- Scene `home`.

Steps:

- **Search.** Play `scripts/shots/keys-search.txt`. `side` leaves three rows: the side panel, a session beside and a question on the side.
- **Record.** Play `scripts/shots/keys-recorded.txt`. The row says `Press the keys. Esc cancels, ⌫ removes.`
- **Taken.** Play `scripts/shots/keys-taken.txt`. The row names the owner of the key and offers `Move it here`.

## Gotchas

- One key means two things by place. In the code `cmd-l`, `cmd-shift-l`, `cmd-.`, `cmd-\` and `cmd-shift-]` belong to the editor, elsewhere to the chat and the sessions; `cmd-f` and `cmd-g` find in the file there, in the settings on their page and in the conversation elsewhere, and `cmd-shift-g` goes back through the found places while the search of the chat is open.
- Some usual keys are not in `docs/KEYS.md`: `cmd-shift-h`, `cmd-o`, `cmd-shift-v`, `cmd-l`, `cmd-shift-m`, `cmd-shift-i`, `ctrl-space`.
