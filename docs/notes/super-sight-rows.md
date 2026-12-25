## Changelog

- The list of sessions has two groups instead of one: "Needs you" and "Working".
- A row says what its session does, how many steps are left and whether it waits for you: "Running tests, 6 min 2/4", "Wants to install a package", "Ready, tests passed".
- Long names are cut where their meaning ends: "Uneven splits", the whole name stands in the tooltip and in the chat.
- A session that needs you goes up in the list. Nothing changes its place while the pointer moves over the list or ⌘ is held.

## Progress

- `signal::line(session, around, now)` is the one source of a session's sign, words and steps for the sidebar, Home, the palette, the tooltip and VoiceOver: 30 states, a table test in both languages (`signal/line/tests.rs`, samples in `gallery/samples.rs`, drawn in `--gallery` under "States of a session"). `Around` is what the session itself does not know: awaited agents, the queue, a start, a question in the terminal, the names of the checks.
- No raw command, code or words of the model stand in a row. What the model said about its command (`activity_note`) and the first words of its last answer are in the tooltip.
- `GroupKey::Active` became `NeedsYou` and `Working`; a folded `active` of an older `layout.json` is read as `working`. The count "2 need you" and the group are the same list: a session cut off by the end of Usta stands in it for three days, not in Earlier.
- `cockpit/steady.rs` holds the order of the list while a hand is near, by two signs of their own: ⌘ as long as it is down (or until the window is left), the pointer for 5 s after its last move over the list. The order is let go when neither holds, 300 ms after the last one. What the person does to the list (pins, projects) is done at once. ⌘ is heard only when something in the window has the keyboard.
- A row claims only what Usta knows about this turn (`signal/turn.rs`, read once for each change of a timeline): "no files changed" when the turn edited nothing and either ran nothing or git is clean and has no new commits; "Finished" alone when that is not known.
- `SessionTask::is_current`: a new prompt leaves the plan of the last one behind, a step that is touched again brings it back, a deleted step is dropped. `TaskSession::steps_now()` is what a row counts; kept in the JSON of the tasks, no migration.
- `sidebar/room.rs` lets a line travel (`Travel`, `Stay::Moves`), `sidebar/moves.rs` draws it and the plate of the open session.
- `names.rs`: short names by meaning, `reaches` measures a text.

## Design

- Replaces "a session keeps its place when it asks": groups are Pinned, Needs you, Working, then projects. One rule, `HomeKey::of`; a session at its limit stands in Working with the sign of a pause.
- A row of the sidebar: the sign, the short name in `foreground`; beneath it what the session does in `muted_foreground`, in `foreground` when it needs you; on the right `3/5` while it works, is at its limit or was stopped. An ended session has one line and its age. The time of a long step stands only when it fits whole.
- Signs until the small signs come: ring works, quiet ring silent or starting, amber dot needs you, red cross failed, pause at the limit or a message is queued, check ready, quiet check answered (also with steps left), quiet dot not started, dash stopped.
- The palette tells the same line in a lane of its own (`width::LANE_TOLD`), steps at its end; when a row is too narrow, the project goes first.
- Motion 6: a row that changes its place travels 430 ms on `glides()`, on opaque ground above the others, which part on the same curve. Farther than five rows it goes out in 60 ms and comes up in its place in 170 ms.
- Motion 7: the plate of the open session glides to the next one, `glides()`; farther than five rows it is there at once.
