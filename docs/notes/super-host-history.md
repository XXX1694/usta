## Progress

- 2026-12-25. **The window writes through its host (step 7 of N-01, second part).** With `USTA_HOST=1` the window opens the store only to read (`storage/far.rs`); marks, deletions, commits, unsent words and a new history go to the host as `StoreAsk`, everything else as events. `Keeps` (`pen.rs`) is either the own recorder or the link, and the rest of the window does not know which.
- A window sends a copy of a session only once, when it makes the session. After that it asks for a `SessionChange`; the host refuses copies of a session it knows, since it is the only one that publishes them.
- Who reads again waits until the host has written (`Writes::asked_through`): what the window said before is sent first, then the question whether everything is on the disk.
- A history that is shut, damaged or being copied looks the same as before, `history_damage.rs` and `history.rs` run against both.
- The host writes into the journal of its window (F-09).
