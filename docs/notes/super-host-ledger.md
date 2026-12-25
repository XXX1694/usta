## Progress

- 2026-12-25. **The host writes the history (step 7 of N-01, first part).** `usta-host run --data <folder> --store <file>` opens the store, updates it if needed, puts to rest every session the last host took along (all of them, not the last 48), writes down what comes over its bus and holds the bridge at a socket. Without `--store` it holds terminals only. The window does not use this yet.
- Everything a window says goes through one clerk, in order: events to the bus, `SessionChange` to the host's own copy of the session, `StoreAsk` (commit, marks, delete, unsent, new folder) to the store with an answer. Typing does not wait for the store.
- `Welcome.ledger` and the frame `Ledger` say whether the history is being opened, open or shut and why. If it is shut, terminals work, writes are refused with the reason.
- Moved to `ade-core`: `rested`, `Tidies`. The host's log is `host/host.log`, emptied at the next start once it is over 1 MiB.
- Tools without a window answer "The Usta window is closed"; the way to the window is the next part.
