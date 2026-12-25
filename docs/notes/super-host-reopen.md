## Progress

- 2026-12-25. **The next window finds what the last one left running (step 8 of N-01).** The host keeps with every terminal what the window said it is (`Spawn.about`: agent, shell, Run, Setup, Push, with its command and folder) and tells it in `Welcome.terminals`. A new window reads the history, opens these tabs again on the snapshot of the host, and asks the host for the living sessions as they are now: what is not in the store (when the agent was last heard, its mode, its helpers) comes from there.
- Found terminals say `Found`, not `Started`: a session in the middle of a turn stays in the middle of its turn.
- A card that waits at the host waits in the next window too, with its whole command, and it can be answered there. Rows of a living session are not closed when they are read from the store: the host closed the dead ones when it began. If something of a session was heard before its history was read, both are put together.
- An answer the host did not take (it is another host by now, or the card was not shown to this window) brings the card back and says so.
- `far_kill.rs` holds N-02 with real processes: the window is killed with `kill -9` in the middle of a turn, the stand-in agent goes on, asks while nobody looks, and the next window shows the whole turn and answers the card. It is a `sharp_` test and needs `usta-host` beside `ade-ui`.
