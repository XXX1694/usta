## Changelog

## Progress

- 2026-12-25. **Points to go back to know whose the files are** (`ade-git/src/checkpoint/{foresee,mine}.rs`, `ade-bridge/src/engine/keeper.rs`). There is no window yet, this is what it will stand on.
  - `Checkpoints::foresee` tells what a return would do and changes nothing: what becomes as it was, what goes, what comes again, what stays and why (ignored, too large, a repository of its own), whose changes they are, and a mark of the files as they were seen.
  - `go_back_as_seen` refuses when the files changed after the look (`ChangedMeanwhile` with their names) and leaves the files it is told to leave. "Undo" is a return to the point it kept before.
  - Besides the point before each message there is a mark when the agent comes to rest, and one when it goes on by itself. What changed between a rest and the next message is the person's; a file both changed is the person's as a whole. A turn that has no mark at its end says that nobody knows (`knows_mine`).
  - The marks are taken one after another in the order of the session, so a quick next message cannot come before the end of the last turn.
- Points are kept for 30 days, 200 for a session, and as long as the store of a folder is under 1 GiB. Then the oldest go.

## Known issues

- What a person changes while the agent works counts as the agent's.
- What the agent changes in the first moment after it goes on by itself may count as the person's. It is left alone then, not lost.
- The points of a folder grow with every turn now, not only with every message.
