# Settings

One page that applies at once: new sessions, Claude Code, look, terminal, editor, system, projects, shortcuts, connections, usage and Usta itself.

## Sub-features

- `set-new-sessions`: model, effort, permissions and orchestrator of new sessions.
- `set-claude`: device tools without asking, asking before what cannot be undone.
- `set-terminal`: size of the letters and Option as Meta.
- `set-editor`: Vim keys and the languages that are formatted on save.
- `set-motion`: reduce motion, as in macOS or by hand.
- `set-file`: a settings file with a mistake is told and never written over.
- `set-escape`: Escape goes back to where one was.

## How to get to it (user POV)

- `cmd-,`, `id:bar-settings` in the left corner of the bar, `Usta` > `Settings…`.

## Driving it with the driver

One picture: `scripts/feature.sh settings`.

Preconditions:

- Scene `home`.

Steps:

- **Open.** Play `scripts/shots/settings.txt`. The chapters stand under each other in one column.
- **Far below.** `scroll id:settings-scroll 0 -2600 pixel`. Shortcuts, usage and Usta come.

## Gotchas

- Some settings are only in the file: `team_by_size`, `compact_at`.
- The settings of the queue stand on Home, those of a project on its page.
