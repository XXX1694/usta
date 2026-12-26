## Changelog

### Fixed

- "Bring into the project" never replaces a file that only you have. If the new commits bring a file you already keep out of git, or change one git was told not to look at, nothing is touched and the file is named.
- After "Stop" the chat says "You stopped it" at once, not "Thinking" for up to three seconds.
- The last sign of the line of work changes once, when the checks are judged, and a question that changed nothing no longer wears "tests passed" or "tests failed" of the turn before it.
- "Save and commit" takes a file that was opened through a link to it.
- The earlier requests of a chat come back by themselves when the history could not be read the first time.

## Progress

- `take_in` asks `hidden::refuse_early` as the two merges do, and its own merge runs with `--no-overwrite-ignore`: git honours that key for a fast-forward, so a file that appears after the look is refused too. A three-way merge ignores the key: `join` holds the places with `Reserved`, `merge_here` has only the look before it.
- The last sign of the line comes from `signal::Around`, the same facts as the word of the sidebar and of Home (`signal/checked.rs`), and `workline::the_last_sign_is_the_word_of_the_state` holds it against the word that is drawn. The status bar at the bottom speaks of the session: after a question it may still say what the last work came to.
- `cockpit/known.rs` and `session/page.rs` were taken out of the two files over 400 lines.
