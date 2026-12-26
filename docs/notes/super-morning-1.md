## Changelog

### Fixed

- In the morning a finished task of the night is simply ready: "Ready, tests passed", "Ready to commit". Before, Usta closed its agent a minute after the end and then said that something had stopped Claude Code. Write to it and the agent comes back by itself.
- The same holds wherever Usta itself closes an agent that has finished: when the next task takes over the worktree, when you quit and stop everything, and when Usta updates.

## Progress

- **Usta remembers that it let an agent go, it does not guess it from the exit.** `SessionChange::LetGo` is written before the signal: the session is `Done` without trouble and its last words are the fact `let_go`, so the decision lies in the store (no new column) and outlives the window and the host. `TaskSession::was_let_go` reads it. A turn that was cut stays `Cause::Cut`, a turn the person stopped stays "You stopped it".
- Every end Usta asks for marks the seat first (`Seat::lets_go`), and `End::by_usta` carries it to the window. The window then says nothing about the session: whoever ended the agent has already said what it is. Any other exit is told as before.
- Whoever was let go stays in the sidebar for three days or until it is archived, like the sessions that were open when Usta was quit, and its chat shows no "Session ended" and no Resume.
- An agent of the queue is not let go in the name of the session while the person has another agent in it: `Drive::lets_go` looks at the other seats first.
- A variant the person did not take is ended, not let go, and does not come back to the sidebar.

## Known issues

- Sessions that an earlier Usta already marked as stopped keep that mark, also those of the update from 0.8.0 itself: the old host ends its agents the old way once more.
