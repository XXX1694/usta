## Progress

- 2026-12-26. **Guests live in the host** (`ade-host/src/guests.rs`). A window asks with `BusEvent::Guest`: it crosses as every other word, in order, counted, and is sent again after a break of the line. The turn goes on when the window is killed.
- Every process of a guest leads a session of its own, and the host knows its number: such a program cannot knock at the socket of the host, a host with a guest does not leave, and nothing is left behind when the guest ends.
- The store has one more column, `sessions.guest`.
