## Changelog

- A long chat opens at once: Usta reads its end, and the rest comes while you scroll up. Until now a chat of more than 1 500 rows lost its beginning; now every row is there.
- Details of sessions older than 30 days are packed in the background. Nothing is deleted and nothing reads differently. Settings, Usta, Session history says what your history weighs and how much of it is old.

## Progress

- 2026-12-25. **Store schema 10.** `sessions.packed_at`, `trace_events.runs_git`, an index over `parent_id`, an index over the landmarks of a session (prompts, agents, letters, device steps). 0.5.x does not open it; the copy of before the update is offered there.
- 2026-12-25. **Old details are packed** (`store/details.rs`). Measured on a real store of 10 MB, 8 sessions and 2 113 events: the payload of commands and tool calls is 94 % of all details, and the 1 341 events of 512 bytes and more hold 97.5 %. So exactly those are packed, each by itself: 7.9 MB become 3.5 MB, the file goes from 10.1 to 5.5 MB. Packing 64 events together would save another sixth and make every page slower to read. It begins 20 s after the start, 64 events in a transaction (at most 18 ms), a pause of 50 ms between them, and again every day; a kill in the middle loses nothing (a test kills a process). When a tenth of the file is free, `VACUUM` gives it back.
- 2026-12-25. **A chat is read page by page** (`store/pages.rs`, `cockpit/pages.rs`, `session/pages.rs`). A page is 300 events, up to 600, and begins at a message of the person, else at one of the agent, so no row is cut in two. An agent that has a step on the page comes whole, with every step, so its counts are right. Beside the page the opening reads what other places count: every agent, report and letter of the session and the last 3 000 steps for Team, the last 200 device steps for Preview, the last 200 messages of the person for ↑. A made up session of 20 000 events, 98 MB, dev build: all of it 148 ms, its last page 12 ms, a page before it 2 ms, and the window has 320 events to lay out instead of 20 000.
- 2026-12-25. The page before is read when fewer than 24 rows are above the view. The rows come in above, and the text does not move under the reader; a test scrolls through a whole chat and compares every frame. While the scroll bar is held nothing is read. Home goes to the very beginning, a click on an agent in Team or on a redrawn drawing reads back to its place. Rows read back by hand are not cut away again when new ones arrive.
- Known: the suggested commit message looks only at the turns that are read, so after a restart it may name the last task of a very long uncommitted stretch and not its first. "A new history" after a damaged one takes over the rows that are read, not the whole chat.

## Design

- **Session history** in Settings, Usta: the weight of the store on the right, before it in quiet ink what is older than 30 days; the tooltip says that nothing is deleted and what the copies from before updates take.
- **Earlier messages** have no button, no line and no spinner: they are there before the reader arrives. When they cannot be read, a notice says so once.
