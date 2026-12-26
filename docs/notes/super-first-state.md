## Changelog

### Changed
- One word about the state of work everywhere: the sidebar, Home, the bar and Changes read the same proof. When the agent ran the tests and nothing changed since, the row says "Ready, tests passed"; when they fell, it says so and the session waits for you.
- A question that changed nothing does not take back "tests passed".
- After a commit a new task takes Changes back to the edits that go on; the last commit no longer stands there while the agent works.
- "Continue" stands in the chat as the event "Continued", not as an English message of yours.

### Fixed
- A session that was cut off or stopped says "Change not finished" in Changes, not "Ready to commit". The button stays.
- A commit is named with a whole thought of up to 72 letters. A longer request goes under the first line, and you see both before you commit. A request that holds a password, an address or a path of this Mac stays out.
- `.ade/config.toml` that Usta wrote is signed "written by Usta" in Changes and does not take back "tests passed". A line that somebody else changed there still does.
- The headline of Home ends a cut name with three dots, not four.

## Progress

- 2026-12-26. **Who says whether work is checked**: `evidence.rs` of the window, `Checked::of(session, judged)`. `Judged` is what a `Proof` says, kept with the proof until the proof or the tongue changes (`cockpit/proofs.rs`), so a draw of Home reads it and does not count it. The bar, a row and Home ask this one function; Changes shows `Judged::evidence` whole.
- A proof counts for the last turn that did something: turns that only read keep it (`Turns::last_worked`).
- Proofs of all sessions at rest in a folder are read when git of that folder changes, not of the open chat alone. One that is no longer proven is not read again.
- What fell is known to `CockpitState::fell` beside the moods of the PRs, so that the sidebar, Home and the count in the bar put the session in one place.
- `own-configs.json` in the folder of Usta keeps the text of each config as Usta wrote it. The file is Usta's while its text is the same, letter for letter.

## Design

- A row speaks of checks in the words of the proof: "Ready, tests passed", "Tests failed", "Finished, not checked". It never shows a typed command: two checks or an unknown command are "checks".
