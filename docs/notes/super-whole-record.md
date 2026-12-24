## Changelog

- However much the agents say at once, all of it is saved. If something cannot be saved after all, the chat says how many lines are missing.

## Progress

- 2026-12-25. **The recorder has a queue of its own (F-10).** `EventBus::record()` never skips, before that the recorder heard the broadcast and lost what came beyond 8,192 events. `spawn_recorder` takes this queue, a subscription does not fit any more.
- What waits for the disk is bounded by bytes, not by count: 256 MiB (`MAX_BYTES`). A line that changes while it waits takes its first place with its last state, so a message that grows piece by piece is one line. The end of a session or a project is a border nothing crosses. Beyond the bound the oldest lines go.
- A line that was lost, for want of room or because the store refused it five times, is counted per chat. Once the store writes again the chat gets one row, "A part of this chat is not saved", with the number; it is saved too. A line that comes again is taken off the count.
- Not covered: events that are still waiting when Usta is quit and the store does not write within the attempts at the end. They are named in the journal only.
- Measured with 100,000 lines of 300 letters published in 0.5 s while another connection holds the database for 1.5 s and then again and again: all are written, the process peaks at 132 MB.
- The answer of a person hears no `Lagged` either: the engine has its own queue since F-06, a test presses Allow while the engine is down and lets 5,000 events pass.
- Known: after a burst beyond the broadcast the window reads the history again after 0.4 s (`cockpit/history.rs`, `resync`). The recorder may still be writing then, so the newest lines can be missing on the screen until the chat is opened anew; they are in the database. It should wait for `Recorder::flush`.
- Before Usta quits it waits up to 1 s until every session has worked through what the bridge had accepted (`Bridge::ending`), then the recorder writes it down. A session that is stuck longer loses what waits in its queue; the journal says so.
- After the review of F-06: who is at work in the same folder is counted right before the files go back, not when the wish is handed out. A session that fell leaves one row in its chat, "Usta missed a moment of this chat", and while it is silent the window says that one of the agents is not heard, not that all are heard again.
- Known, older than this work: while the transcript of a session cannot be read, a change of its folder or branch by the window counts as late and is dropped (`learn.rs`).
