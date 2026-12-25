## Changelog

- Agents outlive the window: close it, and they work on. Quitting asks whether to leave them or to stop all.
- A queue of tasks for the night (⌘⇧N): two at a time, each in its own worktree, a fifth of the plan stays yours.
- In the morning Home says what is done, what was checked and what was not, with the time, the price and the diff.
- After a used up limit, a lost network and a crash the queue goes on by itself. Without a network nothing new begins.
- A question waits in its card for twelve hours.
- A project Claude was never opened in says so in the task form and over the queue, with a button that opens it: its question about trust would stop the whole night.
- A restart for an update stops the agents it says it stops, also those that only stand.
- "Undo" of a return touches nothing when the files could not be compared, and Enter goes back.

## Progress

- 2026-12-25. **The door of the night is open.** `closed::Part::Host` is gone. `USTA_HOST=0` closes it again for one run: agents live in the window as before. To close it for everybody, revert this one commit.
- An agent that fell in the middle of a turn never went on: its session still looked at work, so nothing was typed. Now the host says that the turn is over before it starts the agent again (`Drive::comes_to_rest`), and the engine believes a rest that is newer than its own (`engine/learn.rs`). Claude Code sends no `Stop` after a hook answered `continue: false`: seen live, 2.1.358, twice.
- The words of the pause decide whether the work goes on. With "Do nothing more now" the agent ended its turn after `continue` without doing anything; now the words say that the next message ends the pause (`queue/line.rs`). One live run each, Haiku, the hook was a stand-in.
- An agent that ended while its text was being typed was started twice or not at all. The end now waits for the answer of the delivery (`Live::ended`), and the delivery does not wait for an agent that is gone.
- A host that leaves lets its queue rest before it ends the agents: their end is no fall of theirs. A task that was begun goes on with its conversation and never begins anew (`Rise::GoesOn`).
- A text with a key is heard although its echo hides the key, and a finished task forgets the key.
- A project without a commit is worked on in its own folder: there is nothing to make a worktree from.
- The price of a task is the sum of its runs; Claude Code counts from zero after `--resume`, seen live.
- `git add -f .env` and a commit in another folder of the same command are asked about (`secret_guard.rs`).
- The night after two reviews (`ade-host/tests/all/pauses.rs`): the pretended agent now sends `StopFailure` as Claude Code does, and the clock of a test goes ahead (`time::goes_ahead_for_all`) instead of being waited for. A session is brought to rest before `continue`; silence counts from the moment the work went on; a network and a server cost the one continuation, not the task; a task is not over while its command runs, for 30 minutes at most.
- "Stop all" pauses the queue (`QueueDo::WaitForThePerson`), a restart does not. Who was at work is put aside (`QueueNews::IsPutAside`), and that is no fall.
- What Usta may type by itself is a type, `OwnWords`: a task, `continue`, a message the person put ahead. `ways.rs` holds the list.
- A resumed conversation counts its price from nothing, so `spending.rs` is told when a run began (`TaskSession::counts_from`).
- Whether Claude Code honours a hook timeout of twelve hours was not seen live. If it does not, the menu stays in the terminal without an end.
- Trust follows the git root, and only a person gives it. `cockpit/unopened.rs` reads it in the background (`ade_bridge::greeting`) when the form opens, a task comes, the window is back or an agent stops greeting. The text of the form waits in `Unopened::draft` while Claude is opened.
- `tests/all/live_night.rs` sleeps: it runs the real Claude Code over a folder a person trusts (`USTA_LIVE_GROUND`, `USTA_LIVE_HOST`) and stops at the question of trust.

## Design

- The hour of a message holds two signs, the pencil and the way back; Tab goes through them in this order.
- Scenes `queue` and `morning` show both screens without a host.
- The morning stands in columns: time and price, lines, a button of 76. Who did not work has no time. The sentence over it says three numbers at most.
- A dialog with a long list keeps its answers in the footer of the kit; only the list scrolls and fades.
