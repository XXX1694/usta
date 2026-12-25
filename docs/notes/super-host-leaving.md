## Changelog

- Behind the closed door, not in a release: quitting while agents work asks whether to leave them working or to stop all.

## Progress

- 2026-12-25. **Leaving with a choice (step 9 of N-01, N-03).** With a host, ⌘Q counts what goes on: agents at work, agents that wait for the person, other programs. "Leave them working" has the focus and only closes the window, "Stop all and quit" ends every program at the host (SIGHUP, after 3 s SIGKILL) and waits up to 5 s. If nothing is at work, idle agents are stopped without a question, as today. Logging out, restarting and shutting down the Mac ask as before and stop everything.
- A scenario that plays on a device still asks the old question: it needs the window.
- Without a window: `usta-host stop --data <folder>`.
- Not here yet: Usta staying in the Dock without a window, notifications of the host, the sentence about a Mac that stays awake (piece 11), "When I quit" in Settings.
