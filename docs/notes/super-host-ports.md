## Progress

- 2026-12-25. **Whoever keeps the history lends the ports of the worktrees.** `ade_git::Ports` says who remembers them: without the host it is the store itself; with the host the window reads the store and asks the host to write (`StoreAsk::LendPort`, `FreePort`), and reads again to see whether the block became its own. Before this the window was a second writer of the history while the host was there.
