## Progress

- 2026-12-25. **The morning of a task (piece 13).** When a task is over the host puts together what happened without a model: `Morning` in `ade-core/src/queue/morning.rs` holds the outcome, the joined proof (`Proof::joined`: the last word of every check, a later change ages it), what needs a look (no checks chosen, checks that did not run, a private file, a question at the end, a fall, a shared folder) and the cost (time and dollars of its runs, the plan before and after). "Proven" needs a check that passed and still holds. It is kept in `queue_tasks.morning` and told as `QueueMorning`; a proof that comes later makes it anew, a host that rises catches up.
- Not here: the diff of the task's branch against its base, the screen.
