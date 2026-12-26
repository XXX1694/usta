## Changelog

- Vim keys in the code, by choice in Settings, off until they are chosen: commands, insert, visual and visual lines, motions, text objects, counts, registers, the dot, search and the commands after a colon. The shortcuts with Cmd stay. The mode is read in the bar at the bottom.

## Progress

- 2026-12-26. `ade-vim` has no window: a key, a text and a cursor go in, one edit, a cursor and wishes (save, close, undo) come out. 475 lines of `tests/all/as_vim_does.txt` are what the real Vim 9.1 did with the same text and keys; a new command is added there the same way.
- Not there: marks, macros, `it` and `at`, blocks of columns, `:g`, `:e`, windows of Vim. `u` takes back a command together with what was typed after it: the window remembers the text before each command and walks the undo of the field until it stands there (`editor/vim/steps.rs`).
- Undo of Vim is kept for every file apart. The start of an insert goes along with lines the agent brings above it, so `.` repeats only what was typed. The text is copied once after a change, not at every key.
