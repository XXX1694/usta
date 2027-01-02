# Settings

One page of islands that applies at once: a list of the chapters with a search at the left, and each chapter an island of its own beside it: new sessions, Claude Code, connections, local model, look, editor, terminal, system, projects, usage, Usta itself, what stays on this Mac and shortcuts.

## Sub-features

- `set-chapters`: the list at the left names every chapter, a click or Enter brings its island to the top, and the list shows where the page stands.
- `set-search`: `cmd-f` and words narrow the page to the chapters and rows that hold them, by the name of a setting, by what is told about it and by the words of its buttons and its chosen value; a shortcut is found by its name or its keys.
- `set-new-sessions`: model, effort, permissions and orchestrator of new sessions.
- `set-claude`: device tools without asking, asking before what cannot be undone.
- `set-terminal`: size of the letters and Option as Meta.
- `set-editor`: Vim keys and the languages that are formatted on save.
- `set-motion`: reduce motion, as in macOS or by hand.
- `set-lid`: `Work with the lid closed` under System, off until the person switches it on. One line warns about a bag; `More` opens when the lid brings sleep again and what is not seen.
- `set-report`: `Problem or idea` under Usta, its own row with `Report…`.
- `set-file`: a settings file with a mistake is told and never written over.
- `set-escape`: Escape empties the search, then leaves its field, then goes back to where one was.

## How to get to it (user POV)

- `cmd-,`, `id:bar-settings` in the left corner of the bar, `Usta` > `Settings…`.

## Driving it with the driver

One picture: `scripts/play.sh feature settings`.

Preconditions:

- Scene `home`.

Steps:

- **Open.** Play `scripts/shots/settings.txt`. The list of chapters stands at the left, the islands under each other beside it.
- **A chapter.** `click id:settings-to-usage`. Its island comes to the top and its row is chosen. Its island is `id:settings-usage-chapter`. The same two ids, with its name in the place of `usage`, has every chapter: `new-sessions`, `claude-code`, `connections`, `local-model`, `look`, `editor`, `terminal`, `system`, `projects`, `usage`, `usta`, `here`, `shortcuts`.
- **Search.** `key cmd-f`, `type sounds`. Only System stays, with the rows that say it. `key escape` brings the page back. Words that are nowhere give `id:settings-nothing` with `Clear search` (`id:settings-reset-search`).
- **The chapter list.** In a window too low for all of it the list keeps whole rows, cut by a hairline, and scrolls; the title and the search stay.
- **The keyboard alone.** `key cmd-f`, `key down` goes into the list, arrows walk it, `key enter` opens the chapter, and the next Tab stands on its first control.
- **The lid.** `click id:settings-to-system`, then `click id:settings-lid-closed`. Run it with `USTA_HOST=0`: the picture needs no host, and a host would hold the real lid of this Mac as soon as an agent works.

## Gotchas

- The last chapter comes as near to the top as the end of the page lets it. The list still marks the one that was asked for.
- The words of the search are gone when the page is left.
- Some settings are only in the file: `team_by_size`, `compact_at`.
- The settings of the queue stand on Home, those of a project on its page.
