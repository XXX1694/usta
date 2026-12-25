## Changelog

- ⌘⇧F searches the text of the project. It used to open the palette.

## Progress

- 2026-12-25. The project is searched and replaced in a tab of the code (`editor::hunt`): `model` holds the rows and is pure, `stream` is shared with `%` of the palette, `swap` makes the edits. A line is replaced only if it is still what was shown.

## Design

- The list has rows of one height (24), the replacement stands under its line: struck out on red, put in on green. The button names what it will do, «Replace 18 in 3 files», and is there only while the replacement is shown.
