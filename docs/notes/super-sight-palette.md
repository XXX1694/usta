## Changelog

- Search in the sidebar opens the command palette, the one place where everything is found; ⌘⇧F opens it too.
- What you type is found by the start of a name first: "comm" gives Commit, not Changes.
- The palette offers Commit, Push, Open PR, Merge and End session, only while they are possible.

## Progress

- The palette orders its rows itself (`command_palette/rank.rs`); the kit's own filter is off, because it keeps the order of the list. A row has names (its label and, in another language, the English one) and words that only belong to it.
- `shortcuts/step.rs` holds the steps of the open session. `possible` decides which are offered and is asked again before one runs. When `Next::of` of Changes is there, `possible` should ask it.
- The words of `sidebar/`, `session_menu/` and `command_palette/` come from the catalogue.
- Gone: the field in the sidebar, the action `SearchSessions`, the query of `sidebar_groups`.

## Design

- **The palette** finds in this order: the whole name, its start, the start of a word in it, the middle, a word that belongs to it. Words may come in any order, ё is е. The section with the best hit stands first. Earlier is ranked like the others, but when it arrives while something is typed already it stands last until the next letter, so no row moves under the hand. A command has the names people use beside its own: "Коммит" for Commit, "Мерж" for Merge. Nothing found says what was typed: "Nothing with “word”".
- **At rest** the palette shows who waits, three sessions more, three projects and then the commands, so one sees that there are commands. The open session is not listed, the folder of a project only when two have one name. Commit says how many files go in.
- **A step from the palette** (Commit, Push, Open PR, Merge, End session) belongs to the session it was offered for. End session always asks from here, because one letter too few could have chosen it.
- **Search in the sidebar** is a row like Home and New session. Its key ⌘K stands at its end in the quiet ink of a readout, also without the pointer: the row used to be a field, and the key is what replaces it.
- Keys: ⌘⇧F is one more key of the palette; the row "⌘⇧F, Search the sessions (shows the sidebar first)" goes. Commits has the sign of a tree (`GitGraph`), so it does not look like Commit.
