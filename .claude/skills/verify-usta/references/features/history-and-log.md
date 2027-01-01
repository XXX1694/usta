# History and log

Sessions are kept in a file on this Mac. A damaged or a newer one never costs the old one, and what goes wrong inside Usta stands in a log without names.

## Sub-features

- `hist-kept`: projects and sessions come back.
- `hist-damaged`: a damaged history is kept and a new one begins.
- `hist-newer`: going back to an older Usta offers the copy from before.
- `hist-weight`: says what the history weighs; old details are packed.
- `hist-log`: a log of what went wrong, without messages, keys or names.

## How to get to it (user POV)

- `Settings` > `Usta` > `Session history` and `Show log`.

## Driving it with the driver

One picture: `scripts/play.sh feature history-and-log`.

Preconditions:

- `--data` with a file that is damaged by hand. The demo has no file.

Steps:

- **Damaged.** Start with a broken file. A line says so with `Details` and a button that begins a new one.

## Gotchas

- Never start a build of one's own with the real history of a person, nor with a copy of it: hooks in real projects would be written anew.
