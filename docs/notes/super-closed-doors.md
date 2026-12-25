## Progress

- 2026-12-25. **The door asks everybody.** Every command of the palette names its part itself (`FOR_EVERYBODY` or `Some(Part::Code)`), it does not compile without an answer. An action behind a shut door is gone from the palette, the menu bar with its submenus and every table of keys, the terminal's and the live screen's too, and its handler does nothing if it comes all the same (`shortcuts::anywhere`): a forgotten button opens nothing. Samples of `--gallery` and scenes of `--scene` can be behind it as well.
- `closed.rs` holds that every name behind a door is the name of an action, a sample or a scene that exists, and that a command and its action stand behind the same door. `as_in_a_release_without` shuts any action for a test.
- `as_in_a_release` is true for one thread: work in the background of a test sees the doors open. Ids that a part draws (`marks`) cannot be checked for spelling, only for absence.
