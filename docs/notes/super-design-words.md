## Changelog

- A plain terminal is called Terminal everywhere: the menu of new terminals, its tab, the list of agents and the services.
- In Russian the command palette has one name, "Палитра команд", and money shows a comma everywhere.
- The palette heads the best match, ends on a whole row, and offers `@` and `:` only while a file is open.
- Session names in the strip are whole while there is room, and the menu of `+N` opens under the strip, as wide as the list of projects.
- The list of projects grows with the size of the text and gives hidden buttons no room.
- The corners of the terminal follow the island.
- Settings → Look: the switch that follows macOS stands first and says which themes it picks; accents show their colour.
- Settings → Projects: with no line of Usta anywhere, one quiet line and no button.
- Settings → System: one short warning under the closed lid, the rest behind More.
- Settings → Only on this Mac: the weeks are a table, and forgetting the numbers asks first.
- Settings: the chapter list keeps whole rows in a low window, an empty search can be cleared, and a problem is reported from a row of its own.
- The report dialog says that Usta posts nothing before its buttons, and fits the smallest window with large text.

## Design

- The list of projects and the menu of `+N` are `strip::POPOVER`, a size of the text, and begin at the foot of the head of the window.
- A pill's name is whole up to `strip::NAME_WHOLE` while there is room, the open one first; `strip::NAME_MOST` holds only where the strip is tight.
- The list of the palette is as high as its last whole row (`command_palette/fit.rs`).
- A list of chapters that does not fit keeps whole rows and is cut by a hairline (`settings/rows_whole.rs`).
- A counted history of several weeks is a table: parts are lines, weeks are columns, an empty cell is a middle dot.
