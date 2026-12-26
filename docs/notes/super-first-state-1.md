## Changelog

### Fixed
- One word about the state of work everywhere: a row of the sidebar, Home, the chat, the bar and Changes read the same proof. "Ready, tests passed" is over the moment you edit a file yourself, also when you asked the agent something in between. When the agent ran the tests itself and nothing changed since, the row says that they passed; when they fell, it says so and the session waits for you.

## Progress

- 2026-12-26. **Who says whether work is checked**: `evidence.rs` of the window, `Checked::of(session, judged, pass_is_over)`. `Judged` is what a `Proof` says, kept beside the proof until the proof or the tongue changes (`cockpit/proofs.rs`), so a draw of Home reads it and does not count it. The bar, a row and Home ask this one function; Changes shows `Judged::evidence` whole.
- `Passed` of a session is believed while the last known proof, even one of an earlier turn, still holds (`Cockpit::pass_holds`), or while checks of this turn are newer than that proof: the proof comes half a second after the turn.
- A proof counts for the last turn that did something: turns that only read, by tools or by commands, keep it (`Turns::last_worked`).
- A save in Code ages the proofs of the sessions of that folder at once (`Cockpit::a_person_saved`), also in a folder without git. An edit from another program is seen when git of the folder is read again; then the proofs of all sessions at rest there are read, not of the open chat alone.
- What fell is known to `CockpitState::fell` beside the moods of the PRs, so that the sidebar, Home and the count in the bar put the session in one place.

## Design

- A row speaks of checks in the words of the proof: "Ready, tests passed", "Tests failed", "Finished, not checked". It never shows a typed command: two checks or an unknown command are "checks".
