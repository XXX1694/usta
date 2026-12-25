## Changelog

- One button of the window is filled at a time. Commit, Push and the others give way to a card, to a message you have begun and to a comment on a line.
- A click on the plan limit at the foot of the sidebar opens Usage. Every line there says its share as a number.
- The panel in its own window names its session and can stay with it while you go on elsewhere.
- "Discard all" writes one patch before the first file goes. If a file changes on the way, what was discarded comes back; what cannot come back is named, with Undo. It is not offered while an agent works in the folder, and quitting asks first.
- What you delete is erased from the file of the history: the text is overwritten, not only forgotten.
- In Preview the outline of one phone turns into the outline of the next. The circle of a session that begins to wait closes once. Numbers in the lists roll like the others.

## Progress

- `SessionView::leads` says that the main action is in the chat: an open card, a notice with a repair, or a draft. `Panel` keeps it as `chat_leads`; `Panel::leads` adds a comment with words and an agent at work. `Words::first(leads, ..)` draws the filled or the neutral block. In the feed only the last card that waits is filled, in the quiet column none; the card of the Team tab leads while the chat shows no card. Test `one_filled`: every scene, three tabs, with and without a draft.
- `Cockpit::panel_session` is the session of the panel: the pinned one while the panel is apart, else the active one. Everything in `panel/`, `team/` and the surfaces of Preview asks for it. `in_use` keeps its history and its git alive. Whoever asks for the panel by a command (`reveal_panel`) lets go of the pin. The place is kept as `panel_stays_with` in `layout.json`.
- An action with a known session keeps the panel on it (`show_panel_of`, `reveal_panel_of`): Run, Setup, git in the terminal, Open terminal, a file named by the Team tab. In the panel's window the keys of the tabs, of the terminal and of Run act in its own session (`PanelWindow`). `PanelWanted::types` gives the keyboard to the terminal in the window where it stands.
- A draft that is offered to a session that is not open goes to its kept words at once (`SessionView::takes_in`), so it is there after a restart too.
- `ade_git::discard_every` answers with `Stopped { error, left }`: `left` is what could not be put back, as a patch of its own.
- Spending: a session that was in the store before migration 14 has the mark -1 and begins with its first total uncounted; every other first total counts. After `/clear` Claude Code begins from nothing, `cleared_at` tells it. Whether `--resume` begins anew is not documented.
- `PRAGMA secure_delete` is on for every connection of the store. `FAST` was not enough: it leaves freed pages as they were. FTS5 refuses its own `secure-delete` for a table with `contentless_delete`, so the words leave the index by our merge (`forget_the_deleted`), and the pages it frees are zeroed. Copies of the history that were made before an update keep what was deleted after them.
- `glass/passing.rs`: the old picture goes in 60 ms, the contour travels 430, the new picture comes from the 90th for 240.
- `signal/closing.rs` remembers per session whether it waited, so a row that changes its place still closes its circle.
- Scenes `home-away` and `win`; a scene has a store in memory, so search in talks and Usage work in the demo (`stage/memory.rs`).
- `tests/perf/pair.rs` measures two chats beside each other.

## Design

- **One filled button.** The order is: a card, a repair in the notice, Send, Add to message, the next step of git. Whoever does not lead is the neutral block (`offered`), never smaller and never elsewhere.
- **The panel's own window** has at the right of its tabs the name of its session in the caption size, a pin and the way back.
