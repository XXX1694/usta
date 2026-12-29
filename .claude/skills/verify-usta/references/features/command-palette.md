# Command palette

One field finds files, sessions, projects, commands, words said in old conversations, saved decisions and servers.

## Sub-features

- `palette-open`: opens over the window, Enter takes the first row.
- `palette-commands`: lists every command with its keys.
- `palette-steps`: offers Commit, Push, Open PR, Merge and End session only while they are possible.
- `palette-files`: finds a file by a few letters and makes a new one for a name with a dot or a slash.
- `palette-signs`: `%` text, `@` and `#` symbols, `:` a line, `>` commands.
- `palette-text`: shows lines of the project at once when a word stands only in the text.
- `palette-talks`: finds what was said in any conversation and opens it at that line.
- `palette-decisions`: finds a saved decision by its words.
- `palette-servers`: opens a server of `~/.ssh/config` in a terminal.

## How to get to it (user POV)

- `cmd-k`, `cmd-p` or `cmd-shift-p`. The search at the right of the strip. `Usta` > `Command Palette…`.

## Driving it with the driver

One picture: `scripts/feature.sh command-palette`.

Preconditions:

- Scene `home`. For files and text a real folder with `--data`, or the ground of the demo.

Steps:

- **Command.** `key cmd-k`, `type report a problem`, `key enter` (`scripts/shots/report.txt`). The window of the report opens.
- **Conversation.** `key cmd-k`, then `type` a word of three letters or more. A section `In conversations` comes after a moment.
- **Leave.** `key escape`. The field has the keyboard again.

## Gotchas

- From the keyboard the palette is there in its first frame and gone in the frame of `Escape` or `Enter`. Opened or closed with the pointer it fades over 160 ms and settles from 4 px above; a picture taken right after `click id:strip-search` shows it half there.
- Rows of the text and of conversations come later than the others. Wait for the section, not for a time.
- The palette is the only door to some commands: `Past versions of the file`, `Format this language on save, on or off`, `Mute or unmute sounds` in one press, and `Agent terminal` while nothing asks there.
