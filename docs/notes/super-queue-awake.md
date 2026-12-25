## Progress

- 2026-12-25. **The queue knows a low battery and says when it needs the Mac awake.** With a low battery nothing new begins and nothing goes on after a limit, the reason is `Battery`; who works is left alone. `need_of` (`ade-host/src/queue/need.rs`): a task that is prepared, started, worked on or checked needs the Mac awake; a reset or a set hour within 6 hours needs it only on the mains; a question, a pause and a far reset do not.
- Decided: a task "at 02:00" is waited for like a reset, though the contract names only the reset. Without it an idle Mac would sleep past the hour. To take it back: the `TaskAfter::Time` line in `begins_at`.
- `who_needs_more` joins what the queue needs with the agents at work, one `awake.rs` keeps the Mac for both and tells the queue about the battery. After a sleep past the hour the task begins on waking, within the 4 hours of the contract.
- A Mac with less than 20% and no mains begins no task, so the tests of the queue need the mains too.
