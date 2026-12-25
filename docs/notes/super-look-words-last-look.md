## Changelog

- A dialog with three long buttons no longer runs over its own edge: the row goes on to a second line.
- With large text in a small window the tabs of the right panel, the buttons under the changes, the views of the team and the board of devices no longer lie on one another or run out of the window.

## Progress

- `segmented_within(room, …)` measures its words: when they do not fit it takes the air between them first, then the figures. The head of the team goes on to a second line, the board of devices keeps only its sign, the buttons under the changes wrap.
- `tests/all/wide_words.rs` walks the chat, the team and the preview through both tongues, 100 to 130 % and three windows. `dialogs/tests.rs` does it for dialogs with three buttons.
