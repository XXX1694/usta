## Progress

- 2026-12-25. **The host behind its door, made firm** (`USTA_HOST`, review of the train). A host that holds the lock is found whatever the door says: two would write one history. When it does not let a window in after three tries, the history says so, with a button that ends it and starts another (`ade-host/src/link/away.rs`, `Link::starts_over`). A window at a host never changes the schema (`Store::open_at_a_host`); an earlier host nobody works at is ended and started anew, one with agents keeps them and the history says why it waits (`link/earlier.rs`).
- "Stop all and quit" believes only a host that says `Leaving`. Otherwise `usta-host stop` is sent and outlives the window (`start.rs`, `sends_who_stops_it`).
- An end no window was told of is kept (up to 1,024), and an agent that is still being opened when the person leaves the others working goes on as well.
- Nothing changes for the person: the door is closed.
