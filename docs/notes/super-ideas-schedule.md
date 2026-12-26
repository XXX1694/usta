## Changelog

- Tasks on a schedule: "On weekdays at 09:00 check the dependencies". In the form of a task choose Start, On a schedule. Every run is a task of the queue in a new worktree, with the reserve of your plan.
- Home shows the schedules under the queue with their next run. One click on the switch turns one off.
- A run the Mac slept through is told as skipped and is not caught up with. A run never begins while the one before it goes.
- The morning tells what an agent found when it changed nothing.

## Progress

- **Schedules live in the host** (`ade-core/src/queue/routine.rs` the rule without any I/O, `ade-host/src/queue/routines.rs` its keeper). `Routine::since` is the moment up to which everything is dealt with; what is due is counted from it in the zone of the Mac, nothing else is kept. The rule and the tasks it called are written in one transaction, so a fall in between neither loses a run nor doubles it. A test sleeps through a year at random for all nine choices of days: every hour is either run or told, never both.
- A run that is up to an hour late begins (the lid was opened at 09:20), later it is told as missed. Whether the Mac slept or Usta was closed is not known, so the words name both.
- `QueuedTask::call` names the schedule and the hour a task came from. Missed hours of one schedule are one line until somebody sees it.
- A finished run marks the older, unseen runs of its schedule as seen, but only those that were skipped or changed no file and asked nothing: one finding in the morning, the freshest. Runs with changes stay.
- The proof of a turn is published only when something changed or was checked, so a look around left nothing for the morning. Now the host remembers the commit a worktree began with; when it stands there clean at the end, the morning has `Notice::ChangedNothing` with the last words of the agent. After a restart of the host the beginning is not known, and nothing is claimed.
- A schedule is kept for long, so it holds no key: the host refuses a text with a known key or with a value of the project's private files.
- While a schedule is on, the host stays after Usta is quit, also when nobody works, and nothing is asked about it; idle agents end as they did. The Mac is kept awake for its hour as for a task with an hour: on the mains, from six hours before. After a restart of the Mac nobody starts the host before the window is opened.
- What the store did not keep is refused with `DraftRefused::NotKept`: the form keeps its words, a switch stays as it was, a removed schedule stays known. The same for a task of the queue.
- "Remove" turns the schedule off at once and deletes it ten seconds later, so quitting in between leaves nothing that runs. "Undo" turns it on again if it was on; a run that already waited for its place is not put back.
- Claude Code has `/loop` and `CronCreate`: they live in one session and only while it is open. Claude Desktop has schedules, without the queue, the reserve and the checks.
- N-13: `docs/VISION.md` names the schedule, `ways.rs` holds the words and that a schedule says nothing once it is off.
- Migration: `queue_routines`, two columns in `queue_tasks`.
- The door is `closed::Part::Schedule`.

## Design

- A schedule is a line of the queue with a small grey switch in the margin instead of a number. The next run stands in the column of the reason, how often it comes behind it. Off, the name is quiet and the line says what it was.
- Four schedules at once, the rest folds.
- In the form "On a schedule" puts the days and the hour in the same row and takes the row Where away: every run has a worktree of its own.
