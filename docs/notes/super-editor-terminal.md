## Changelog

- Hold ⌘ over a path in a terminal and it is underlined; ⌘-click opens the file at its line.

## Progress

- 2026-12-25. Paths in a terminal (`terminal/pointing`): `Snapshot::whole_line` joins the rows that the grid wrapped, `ade_files::link::places` reads the path, the disk is asked in the background, and only a file of the project is underlined. The press goes through `PlacePressed` to `Cockpit::open_told_place`, the same way as from the chat.
- Not done: a path that a program itself broke over two rows is not joined.
