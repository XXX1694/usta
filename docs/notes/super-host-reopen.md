## Progress

- 2026-12-25. **The next window finds what the last one left running (step 8 of N-01).** The host keeps with every terminal what the window said it is (`Spawn.about`: agent, shell, Run, Setup, Push, with its command and folder) and tells it in `Welcome.terminals`. A new window reads the history, opens these tabs again on the snapshot of the host, and asks the host for the living sessions as they are now: what is not in the store (when the agent was last heard, its mode, its helpers) comes from there.
- Found terminals say `Found`, not `Started`: a session in the middle of a turn stays in the middle of its turn.
