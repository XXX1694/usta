## Changelog

- ⌘K searches what was said in every conversation, the archive too: from the third letter on, "In conversations" shows the talk, its age and the words around what was found.
- Enter opens the conversation at that place and lights the line for a moment. Escape leads back to the search with the same word.

## Progress

- `command_palette/talks.rs` asks `Cockpit::find_spoken` 120 ms after the last letter; the answer comes from the store in the background. What takes longer than 300 ms is said: "Searching…".
- `Cockpit::reach_place` keeps where the person is bound for until the talk is read. `session/found.rs` goes there: a page is read when the place is above the loaded ones; an event that is not drawn leads to the row before it.
- `shell/way_back.rs` hears Escape before the composer does, so that it does not stop the agent. Any other key but moving around, a click, or another session forgets the way back.
- Nothing found: the word is tried as typed on the other keyboard.

## Design

- A row of a talk has two lines: the name with project and age, beneath it the excerpt, quiet, with what was found in the bright ink. "Archived" stands before the age.
- The found line in the chat stands on `fill::hover` for 1.2 s and goes in 120 ms; with Reduce motion it goes at once.
