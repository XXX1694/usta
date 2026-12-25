## Changelog

- Usta says what a command will do instead of showing the command: "Wants to install a package", "Running tests".

## Progress

- What a command will do is read by one function, `ade_core::wish`: 67 kinds of commands with their words in the catalogue, a weight (usual, noticeable, cannot be undone) and the consequences. The table and its 105 cases are a test (`wishes::every_command_of_the_table_is_told_in_both_languages`), so are the 109 commands of the review (`doubts.tsv`). **In doubt it is "a command"**: `$( )`, heredocs, `sh -c`, `xargs`, `find -exec`, a changed `PATH`, invisible characters, and a known program with arguments that are not understood: a variable, an option that runs another program (`--exec`, `--script-shell`, `--upload-pack`), a config from elsewhere, a path outside the project, a write into `.git` or `.claude`. A step in doubt keeps only what is noticeable or cannot be undone, beside "and run other commands".
- A path is read from where the agent stands: `wish::Place { folder, at }`, the folder of the project and the `cwd` of the hook. A script that was downloaded a step before is "a script from the internet".
- `Fact::Runs(Wish)` is what a command does now, `Fact::Wants(Wish)` what is asked. No raw command and no words of the model stand in `activity` and `attention` any more; what the model wrote about its command is `TaskSession::activity_note`, for a tooltip. `Asked::wish` carries the same wish to the card.
- `session.doing()` gives the fact with `since`. The engine itself turns a step that is over for 2 s into `Thinking` (`Live::thinks_again`), so a window has nothing to time and no extra event is sent between two quick steps. When a short step beside a long one is over, or a request was allowed, the step that still runs is told again. A step that was refused is over. `session.silent_for(now)` is some after 3 minutes without a word while nothing runs.
- `rested_at` is set by the engine and by the window when a session stops working, `seen_at` only by the window (`session.is_seen()`, kept like a name through `Store::keep_marks`), `has_news()` compares them. Schema 12.
- `Toil::Checks` for tests and code checks, `Toil::Waits` also while the agent waits for a subagent in the foreground.
