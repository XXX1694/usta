## Progress

- 2026-12-25. **The host has a parent (piece 8a of the night queue).** `usta-host run` with a history starts `usta-host work` with the same words and waits. A host that falls is raised after 1, 5 and 15 seconds, at most three times in a row; ten minutes of life start the count anew. Its agents are gone with their terminals, the queue goes on as after any fall. A host that leaves in order is not raised, and one that never stood up ends its parent at once, so a window sees the failure immediately.
- `usta-host stop` ends a host that does not answer together with its parent, a signal to the parent is passed on. The lock, the socket and the number in `host.lock` belong to the host itself, the parent holds nothing. A host without a history (terminals only) has no parent.
