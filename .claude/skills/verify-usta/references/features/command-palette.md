# Command palette

One field finds files, sessions, projects, commands, words said in old conversations, saved decisions and servers.

## Sub-features

- `palette-open`: opens over the window, Enter takes the first row. A session that waits has its amber dot after its name.
- `palette-grows`: on Home the palette grows out of the command island (`home-command`) when the pointer calls it, and goes back into it after a click beside it; called by a key it is there at once, and `Escape` takes it away at once. In a session it settles from just above. It is an opaque sheet with a shadow over a dimmed window, and a click on it or beside it reaches nothing beneath.
- `palette-tell`: once plain words stand in the field, `New session with these words` at the foot, or `cmd-enter`, opens the form of a new session with these words as its task; a task that was left in the form stays, and the words stand after it. Nothing goes to an agent before `Start` there. A palette that goes back into the island hears no key.
- `palette-commands`: lists every command with its keys.
- `palette-steps`: offers Commit, Push, Open PR, Merge and End session only while they are possible.
- `palette-files`: finds a file by a few letters and makes a new one for a name with a dot or a slash.
- `palette-signs`: `%` text, `@` and `#` symbols, `:` a line, `>` commands. The foot offers `@` and `:` only while a file is open.
- `palette-best`: what fits the typed words best stands first under `Best match`.
- `palette-text`: shows lines of the project at once when a word stands only in the text.
- `palette-talks`: finds what was said in any conversation and opens it at that line.
- `palette-decisions`: finds a saved decision by its words.
- `palette-servers`: opens a server of `~/.ssh/config` in a terminal.

## How to get to it (user POV)

- `cmd-k`, `cmd-p` or `cmd-shift-p`. The search at the right of the strip. The command island at the foot of Home. `Usta` > `Command Palette…`.

## Driving it with the driver

One picture: `scripts/play.sh feature command-palette`.

Preconditions:

- Scene `home`. For files and text a real folder with `--data`, or the ground of the demo.

Steps:

- **Command.** `key cmd-k`, `type report a problem`, `key enter` (`scripts/shots/report.txt`). The window of the report opens.
- **Conversation.** `key cmd-k`, then `type` a word of three letters or more. A section `In conversations` comes after a moment.
- **Grown.** `click id:home-command`, `wait 900`. With `USTA_MOTION` not `reduced` a film shows it grow; `click 120 700` beside it sends it back.
- **Tell.** `key cmd-k`, `type Add a dark mode`, `key cmd-enter`. In a demo the form refuses to start; with `--data` it opens with the words as its task.
- **Leave.** `key escape`. The field has the keyboard again.

## Gotchas

- From the keyboard the palette is there in its first frame and gone in the frame of `Escape` or `Enter`. Opened with the pointer on Home it grows out of the command island over 430 ms and a click beside it sends it back over 360 ms; opened from the strip search or closed with the pointer it fades over 160 ms and settles from 4 px above. A picture taken right after `click id:home-command` or `click id:strip-search` shows it half way.
- Rows of the text and of conversations come later than the others. Wait for the section, not for a time.
- The palette is the only door to some commands: `Past versions of the file`, `Format this language on save, on or off`, `Mute or unmute sounds` in one press, and `Agent terminal` while nothing asks there.
