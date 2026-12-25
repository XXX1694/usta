## Changelog

- When you log out, restart or shut down while a merge, a commit or a push is being made, the Mac waits and Usta asks first. Until now it asked only for agents, terminals and scenarios, and a merge could stay half done.
- The end of the log is there after a crash, also when Usta wrote a lot in the last moment.

## Progress

What a review of the first stage as a whole found between its parts.

- 2026-12-25. **Git is work for the end of the day** (`cockpit/at_work.rs`, `quit/half_done.rs`). A merge, a commit and a push count when the Mac wants to end Usta; staging, discarding and undoing take a moment and do not. ⌘Q does not ask: git goes on without Usta there, a logout ends git too.
- 2026-12-25. **Leaving does not wait for `VACUUM`** (`store/hurry.rs`). It holds the only lock of the store, seconds on a large one, and leaving gives the last lines three. `Store::tidies_no_more` interrupts the running one (`sqlite3_interrupt`, only while it is the long work that runs, never a write of the recorder) and lets no other begin; `sessions.freed` keeps what is still to be given back for the next start. Measured on 400 MB: while SQLite builds the new file an interruption takes effect mostly within 13 ms (of 13 on a loaded Mac two took 0.1 s and one 0.6 s); the second part, writing back, cannot be interrupted and held the lock for up to 1.4 s. It grows with what stays in the store, so above 500 MB of living data nothing is vacuumed any more: SQLite uses the free pages again, the file only does not shrink.
- 2026-12-25. **One last write.** `storage::put_away` writes the queue, closes the open requests, remembers that it is done, and is what leaving waits for; the last step before the end no longer writes a second time.
- 2026-12-25. **What the log promises at a crash: the last 64 lines** (`journal/tail.rs`), each up to 1 KB, whatever else waits. The writer has a thread of its own, and on a loaded Mac it did not get the processor in the 300 ms the signal handler waits: a queue of 3 000 lines ended with line 461. So the thread that dies writes them itself: every line is cleaned by whoever writes it down, a copy of the last 64 lies in fixed memory, and the handler puts there what the writer has not, after a line with the number of those that are missing. No lock, no allocation. The same at a panic and at a quit, when the usual wait was not enough. A queue of 3 000 lines and a crash, 8 busy processes per core, load 130 to 190: before 124 of 140 runs lost the end, now 0 of 200 (each run is three crashes). Tried and not enough: leaving the older lines out (11 of 100 lost), and a higher class for the writer (7 of 200).
- `free_space` stands once, in `ade-core/src/disk.rs`. `quit::blocker`, `EventBus::publish_handoff`, `DemoFeed::with_config`, `Cockpit::shows_project` and three ids nobody used are gone.

## Known issues

- **One lock of the store for all who read and write.** While another program holds the file, every write waits for SQLite under that lock, up to 5 s, and opening a chat, reading earlier messages and the size in Settings stand behind it. SQLite itself would let them read (WAL). A second connection only for reading heals it; that is a change of `Store` and not for 0.5.1.
