## Changelog

- Claude asks before what cannot be undone, in Auto too: merging a pull request, publishing or deleting a release, a repository or a secret, a forced push to a branch of somebody else, deleting data of Docker. The same for servers: anything that is not plain reading over `ssh`, copying to a server, clusters, deploys, and migrations of a database that is not on this Mac. Settings, "Ask before what cannot be undone". It is a belt, not a wall: a script can still get around it.
- A card names the server and the deed: "wants to restart harbor on harbor-web".

## Progress

- 2026-12-25. **The guard.** `ade_core::guard::asks` reads a command deeply (wrappers, `sh -c`, `$( )`, heredocs fed to a shell, `find -exec`) and names the deed that needs a person. The bridge answers `PreToolUse` with `ask`, for helpers too and for every tool with a `command`; the wish of the card carries `guard`, so the card is the same everywhere. `wish` and `guard` share one set of rules.
- The deep reader of shell lines moved from `ade-bridge` to `ade-core` (`shell_steps`); it keeps the text of heredocs now.
- Not seen live yet: that Claude Code shows the card in Auto after our `ask`, for a helper too, and what a command of Monitor looks like to the hook. Two or three runs in an empty folder with stand-in `gh` and `docker`.
- Known holes: a script in a file, an alias, `echo … | sh`, `python -c`, `make`. An address that stands in a variable (`$URL`) is not seen.

## Design

- A card of the guard is the usual card without "Always allow", with Allow neutral and one quiet line in Auto: "Usta asks about this in Auto too".
