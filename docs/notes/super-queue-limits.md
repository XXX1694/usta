## Progress

- 2026-12-25. **The queue keeps the reserve and stops what goes nowhere (piece 10).** `Halts` of the bridge says "stop" to one agent at its next tool (`continue: false` with a refusal), the turn counts as over when it rests or after 3 s of silence. The driver uses it when a window of the plan comes to the reserve, and when an agent goes round in circles for the second time (the same command failing six times, or a change made and taken back). 30 minutes without a sign and without a tool at work stop a task as well.
- After a reset one task goes first, the others after its first number: a number from before the reset is no number any more. A limit that comes again is not tried sooner than after 15 minutes.
- Agents of the queue are started with `autoContinueAtUsageLimit: false`, so only Usta goes on after a limit; before "continue" the menu of the limit is closed with Esc, only if a menu is shown.
- Not checked with a real `claude`: whether `Stop` comes after `continue: false`, and what the menu of a real limit looks like.
