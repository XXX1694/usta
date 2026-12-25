## Changelog

- Usta says what a command will do instead of showing the command: "Wants to install a package", "Running tests".

## Progress

- What a command will do is read by one function, `ade_core::wish::of` (`wish::inside` with the folder of the project): 64 kinds with their words in the catalogue, a weight (usual, noticeable, cannot be undone) and the consequences. The table and its 105 cases are a test (`wishes::every_command_of_the_table_is_told_in_both_languages`). In doubt it stays "a command": `$( )`, heredocs, `sh -c`, `xargs`, `find -exec`, a variable in the place of a program, a changed `PATH`, invisible characters. What cannot be undone is named also beside something unknown.
- `Fact::Runs(Wish)` is what a command does now, `Fact::Wants(Wish)` what is asked. No raw command and no words of the model stand in `activity` and `attention` any more; what the model wrote about its command is `TaskSession::activity_note`, for a tooltip. `Asked::wish` carries the same wish to the card.
- A step has a beginning and an end: `session.doing_at(now)` gives the fact with `since`; 2 s after a step is over it is `Thinking`, and `Doing::turns_at` says when to draw again. When a short step beside a long one is over, the long one is told again. `session.silent_for(now)` is some after 3 minutes without a word while nothing runs.
- `rested_at` is set by the engine and by the window when a session stops working, `seen_at` only by the window (`session.is_seen()`, kept like a name through `Store::keep_marks`), `has_news()` compares them. Schema 12.
- `Toil::Checks` for tests and code checks, `Toil::Waits` also while the agent waits for a subagent in the foreground.
