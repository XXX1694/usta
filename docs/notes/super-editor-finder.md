## Progress

- 2026-12-25. ⌘K and ⌘P find files, lines and words of the project (C-02), behind the door of the code. `ade_files::search` looks for words in the text with the engine of ripgrep, over what is open and not saved; private files are never read. `command_palette::arranged` is pure: one best row, then the groups in an order that never changes. `finder` ranks the files in the background, `in_text` brings the lines as they come, at most 200.
- Enter pressed before the answer waits for it and goes to the first row.
- `Document::goes_to_a_spot` opens a file at a line, a column or a word. The tabs remember the last 50 files.
- Without a project at hand, and in a release, the palette stands as before.
- To measure: `cargo test -p ade-ui --release --test perf -- --ignored --nocapture fifty_thousand_files`, the line `palette_letters`.

## Design

- Nothing typed: the sessions that wait, recent files, sessions, commands, projects, and a quiet line of signs: `>` commands, `%` text, `:` line. The sign stays in the field as a letter, there is no plate.
- A row of a file: the name with the letters that were met in bold, its folder quiet, at the end who edits it and the letter of git. No icons.
- Nothing found: «Not found», then «Search the text of the project» and «New file … in …».
