## Changelog

- While Claude Code is being installed the wait is counted. After a minute and a half Usta offers the command to run in your own Terminal.
- With a first task in the message box a quiet word says that Enter starts it.

## Progress

- R-02. The words of the first run were in the catalogue already; four sentences follow the specification of Aigerim now. `readiness/patience.rs` holds the counter, the ninety seconds and the way out of a step, `step_words.rs` the sentences.
- "Press Enter to start" stands in the row under the text, not below the box, so nothing jumps while a person types. It is there only in a chat with no entry yet.

## Design

- A wait that shows no progress of its own is counted (`0:42`, tabular figures) beside its sentence. From 90 s on a second, quiet line offers another way.
