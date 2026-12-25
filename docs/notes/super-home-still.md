# Home that rests

## Changelog
- Home stays light with fifty sessions at work: a line that did not change is not drawn again.
- VoiceOver no longer loses the sidebar and the chat while something else on the window moves.

## Progress
- Home is a view of its own (`home::Home`). A row of a session is a view too (`home/row.rs`), and everything it shows is one list, `home/shown.rs::Shown`: the row reads nothing else of the cockpit. The list is made at every draw of Home and compared with the one the row was drawn from. The same list: the row is replayed from the last frame. Another list: the row is drawn in this very frame, not in the next one.
- Fear of a row that stands still is held by `home::tests::still` and `still_session`. A table of twenty facts changes each of them (step, figures, question, name, time, order, pull request, theme, accent, tongue, size of the text, density, pointer, keyboard, width …) and asks that the row was drawn and that the window equals a full redraw, element by element and fill by fill. A field of `Shown` that no fact of the table changes fails the test, and so does a field of `TaskSession` nobody named.
- Measured in instructions of a frame (callgrind on Linux, `tests/perf/overview.rs`, 48 sessions in 12 projects, the same program twice differs by 0.01 %), v0.5.1-beta.28 to this branch with 0.7.0 in it: an update of one session 85.4 to 73.1 million, the same after 2,000 events a session 86.7 to 79.1, a draw where nothing changed 8.4 to 5.4. The six themes lie within 1.5 % of each other under updates and within 6 % at rest, High contrast is the lightest.
- The words of a session's line are made once for the sidebar and Home (`signal/known.rs`): until the cockpit is told something, for a second at most, in one tongue.
- The menu of a project in the sidebar is built for the row under the pointer or the keyboard and for a screen reader; the others keep its room. Twelve projects had cost an eighth of a frame.
- The card of a hovered row reads the session when it opens, so a resting row never shows an old one.
- GPUI keeps no accessibility nodes of a view it replays, so a screen reader lost the sidebar and the chat whenever they rested. While one is there, nothing rests (`kept.rs`), held by `cached_columns::a_screen_reader_hears_the_columns_that_rest` and `still::a_screen_reader_hears_a_row_that_rests`.
- The windows of the tests bind ⌘A, ⌘C, ⌘X, ⌘V and ⌘Z in a field on Linux too (`support/fields.rs`): seven tests left the list of what needs a Mac.

## Design
- A row of Home gets a new fact through `Shown` and a line in the table of `home/tests/still.rs`; it never reads the cockpit while it is drawn. Home itself is never kept whole: inside a kept view that is drawn, nothing kept is replayed (`gpui` 0.3.0, `view.rs`, `refreshing`).
