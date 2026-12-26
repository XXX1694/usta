## Changelog

### Fixed

- "Stop" in the middle of a task of the queue no longer makes it done. The task waits for you, its agent stays, and the next task does not begin. Write to the agent and the task goes on.
- "Every worktree has its own database" leaves a SQLite file alone that was already in the worktree, and says so. A database Usta gave also outlives turning this off and on.
- Stopping a variant in its chat ends that variant, so the ways can still be compared, and the one you stopped can be taken.
- After a restart an agent of the night no longer goes on with the common database when Usta cannot read which one its worktree has.

## Progress

- **A turn the person stopped is not its end.** Stop in the chat, Escape and a question closed in the terminal all come as `Told::Interrupted`. `Sight::news` turns it into `QueueNews::Interrupted`, and the task is `Asked` for the reason `Person`: no new step and no new words, "You stopped it." was there. A stop during the checks is the same, not a failed check.
- `QueuedTask::was_interrupted` is what nobody may go on from by themselves (N-13): it is not put aside with the others when the host rests, an agent that ends then ends the task as stopped by the person, and after a restart of the host the agent comes back to its conversation and is told nothing (`Rise::StandsBy`). If the window has already brought it back, the queue goes along with that one instead of starting a second.
- Only a turn that began after the stop can end such a task, so late words of the stopped turn do not.
- **A SQLite file in a worktree is written over only if Usta made it, or if it lies there as Usta brought it** (`base/brought.rs` reads `slot-N.brought.json`, the files of `.worktreeinclude` and the cloned folders; the format is held by a test of the host that goes the whole way). Rows that are still in `-wal` or `-journal` count as data. An empty file does not. Everything else is `Trouble::WasThere`.
- Turning the databases off keeps the record of a file for the same work. For other work in the same worktree the claim is dropped: whose file it is then, nobody knows.
- `Bases::known_to` tells an unreadable record from none: it closes the common base as an unreadable list does. The host asks it after a restart and has the morning say that the worktree had no database of its own.
- A record that could not be written is `Trouble::NotWritten`. `Yard::equips` refuses such a worktree for everybody, the queue and the window alike: after a restart nobody would know its database, and its checks would go to the common one.
- A link in the place of the file holds no data: the worktree gets a file of its own instead, also when the link came after Usta had given one.
- **A variant is the exception to waiting:** its group is compared only when every variant is over, so a stop in its chat is `Stopped`. Its agent stays for the same minute as after an ordinary end.
