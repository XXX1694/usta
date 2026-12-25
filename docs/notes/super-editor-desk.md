## Progress

- 2026-12-25. The third piece of the editor, still without a window: the tabs (`editor::desk`) and the one line above the text that says why something is not as usual (`editor::reasons`), with its words in `words/code.toml`. The order of the reasons and the words are those of the design.
- `ade-ui` depends on `ade-files` from here on.

## Design

- A file opened for a look stands in one place, and the next look takes it; an edit or a second click keeps it. A new tab stands behind the one in front. After a close the right neighbour is in front, or the left one when there is none. Files of one name are told apart by the nearest folder that differs.
- One reason is told at a time, the eldest, and how many more there are. A file that is gone comes before one that was not saved, that before unsaved text of an earlier day, that before what can only be read. No button is turquoise there.
