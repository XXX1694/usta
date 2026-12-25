## Progress

- 2026-12-25. The fourth piece of the editor, still without a page: an open file. `editor::disk` reads and writes in the background, `editor::document` holds the field, what the file was when it was read, and why it is not as usual.
- Saving joins what the agent changed elsewhere in the file and writes both; where the same lines changed, nothing is written and the text of the person stays as it is. Letters typed while a save is under way stay unsaved. What the save brought comes into the field as one step of undo, and the cursor stays at its word.
- An unsaved text is kept half a second after the last letter and comes back at the next opening. A private file is never kept.
- Not here yet: the choice between two versions of the same lines, the watch over a file that is open, what is left after a crash. `Basis::meets` already says what the agent wrote over; nothing shows it yet.
