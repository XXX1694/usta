## Changelog

- Agents outlive the window: close it, and they work on. Quitting asks whether to leave them or to stop all.
- A queue of tasks for the night (⌘⇧N): two at a time, each in its own worktree, a fifth of the plan stays yours.
- In the morning Home says what is done, what was checked and what was not, with the time, the price and the diff.
- After a used up limit and after a crash the queue goes on once, by itself.

## Progress

- 2026-12-25. **The door of the night is open.** `closed::Part::Host` is gone. `USTA_HOST=0` closes it again for one run: agents live in the window as before. To close it for everybody, revert this one commit.
- An agent that fell in the middle of a turn never went on: its session still looked at work, so nothing was typed. Now the host says that the turn is over before it starts the agent again (`Drive::comes_to_rest`), and the engine believes a rest that is newer than its own (`engine/learn.rs`).
- An agent that ended while its text was being typed was started twice or not at all. The end now waits for the answer of the delivery (`Live::ended`), and the delivery does not wait for an agent that is gone.
- `git add -f .env` and a commit in another folder of the same command are asked about (`secret_guard.rs`).

## Design

- The hour of a message holds two signs, the pencil and the way back; Tab goes through them in this order.
- Scenes `queue` and `morning` show both screens without a host.
