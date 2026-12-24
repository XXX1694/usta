## Changelog

- A session on a slow disk no longer holds up the others: their commands, cards and status lines are answered at once.

## Progress

- 2026-12-25. **Every session has a queue of its own (F-06).** `engine/switchboard.rs` only hands out, `engine/room.rs` holds one session with its queue and its worker. The order inside a session is the order of arrival: a new worker begins only when the last one has put the session down. An ended session has no queue; a late word opens one again with everything the session knew.
- A worker is watched like the other parts of the bridge. A session that keeps falling pauses alone, the others hear nothing of it.
- What sessions share: who orchestrates (`guards.rs`, told by the bus in `publish`), who is at work (counted when a message is handed out, so going back sees a session whose prompt is still in its queue), the proofs (they hear the bus through a queue that loses nothing, before that it was the broadcast that may skip). Limits, crew and checks belong to one session and need no lock.
- `/alive` with a session asks the queue of that session, so a question of a session that is stuck goes back to its terminal and the others keep their cards.
- `EventBus::queue(wanted)` is a queue for one listener that never lags. The engine and the proofs use it.
