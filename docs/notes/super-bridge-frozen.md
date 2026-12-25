## Changelog

- What you forbid holds while Usta stands still. Until now an Usta that had stopped answering let every command and edit of an agent pass after three seconds. Now they are refused for up to a minute, and the agent is told what happened and to try again.
- The time nobody checked what an agent does is told as it was. When several calls gave up at once, Usta used to say up to forty seconds where it was thirteen.

## Progress

- 2026-12-25. **A frozen Usta refuses as a busy one does** (`ade-bridge/src/forwarder.rs`, words in `refusals.rs`). It takes the connection and says nothing, not even to `/alive`: `PreToolUse` is refused for a minute, then let go for 30 s at a time as before. An agent of the host is refused without an end, and the mark `endpoint.stalled` does not let it by. A status line, a kept file or a start of a session that meets a frozen Usta leaves a mark of its own, `endpoint.frozen`: it spares them the next 30 s and silences no guard.
- Waiting longer is no way out: a guard has 10 s in the settings of Claude Code, and Claude Code runs the call when a hook is late.
- An answer of the bridge ends the rest of every hook that gave up before it, and rests that overlap are one line in the journal (`ade-bridge/src/rested.rs`). Seen in the four-hour soak: eight lines for one stop, which fell on the seconds `vmmap` and `heap` looked at Usta.
