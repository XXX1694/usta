## Changelog

### Changed
- After a commit a new task takes Changes back to the edits that go on; the last commit no longer stands there while the agent works.
- "Continue" stands in the chat as the event "Continued", not as an English message of yours.

### Fixed
- A session that was cut off or stopped says "Change not finished" in Changes, not "Ready to commit". The button stays.
- A commit is named with a whole thought of up to 72 letters. A longer request goes under the first line, and you see both before you commit. A request that holds a password, an address or a path of this Mac stays out.
- `.ade/config.toml` that Usta wrote is signed "written by Usta" in Changes and does not take back "tests passed". A line that somebody else changed there still does.
- Checks of the project that write files themselves, format the code or leave a report of coverage, no longer turn "tests passed" into "not checked" the moment they end.
- When the agent ran the tests itself, a question after them does not take "tests passed" back, also when it ran a command that only reads, such as `ls`.
- The headline of Home ends a cut name with three dots, not four.

## Progress

- 2026-12-26. `own-configs.json` in the folder of Usta keeps the text of each config as Usta wrote it (`ade_project::OwnConfigs`). The file is Usta's while its text is the same, letter for letter; the bridge asks it before it calls a file changed after the checks.
- The word "continue" is known by its text alone (`session/items.rs`): one who types exactly this word sees the event too. What goes to the agent is the same.
- What was written between the start of the first and the end of the last check of the project is theirs (`Proof::is_written_by_its_checks`), unless another agent worked in the folder. What a person saves in Code meanwhile is known (`Proofs::saved`) and still ends the pass. An edit from another program in those seconds cannot be told from theirs.
- A command takes a proof back when it may write or is a check that failed (`ade_core::leaves_the_proof_as_it_was`).
