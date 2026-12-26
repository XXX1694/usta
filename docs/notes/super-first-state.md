## Changelog

### Changed
- After a commit a new task takes Changes back to the edits that go on; the last commit no longer stands there while the agent works.
- "Continue" stands in the chat as the event "Continued", not as an English message of yours.

### Fixed
- A session that was cut off or stopped says "Change not finished" in Changes, not "Ready to commit". The button stays.
- A commit is named with a whole thought of up to 72 letters. A longer request goes under the first line, and you see both before you commit. A request that holds a password, an address or a path of this Mac stays out.
- `.ade/config.toml` that Usta wrote is signed "written by Usta" in Changes and does not take back "tests passed". A line that somebody else changed there still does.
- The headline of Home ends a cut name with three dots, not four.

## Progress

- 2026-12-26. `own-configs.json` in the folder of Usta keeps the text of each config as Usta wrote it (`ade_project::OwnConfigs`). The file is Usta's while its text is the same, letter for letter; the bridge asks it before it calls a file changed after the checks.
- The word "continue" is known by its text alone (`session/items.rs`): one who types exactly this word sees the event too. What goes to the agent is the same.
