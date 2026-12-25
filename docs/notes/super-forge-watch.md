## Progress

- `ade_forge::Keeper` follows the pull requests of all sessions in one thread and tells whoever holds it: the window today, the host of agents later. `Rota` under it is the schedule alone: it takes the time as an argument and asks nobody itself.
- Nothing is asked for a session out of sight without a PR. A number comes free from the status line of Claude Code.
- The tables of the forge are one migration. `forge_prs` has the session as its key, not the PR: a PR that is being created has no number yet.
