## Changelog

- A private file such as `.env` no longer goes into a commit by itself. Stage it by hand if it has to be there. When an agent is about to commit one, it asks you first.

## Progress

- 2026-12-25. **`.env` stays out of commits, notices and reports.**
  - A commit from the window with nothing staged takes every file it shows except the private ones, and names them: "The 1 file you see. .env looks private and stays out". A file staged by hand goes in and is named too. The removal of a private file hides nothing and goes along.
  - `secret_guard.rs`: before an agent runs `git add` or `git commit`, the bridge looks whether a private file would go in, and answers the hook with `ask`. Claude Code then asks the person. A file git ignores is nobody's concern.
  - The report somebody copies about a git fault no longer holds the values of the project's private files, whatever they look like. They are read at the moment of the copy and kept nowhere.
  - Tests with a mark in `.env`: the store and its `-wal`, the search, the notices, the copied report, the points (not in the objects of the project, not in a mirror push), a worktree with a loose `.env` is not taken again.

## Known issues

- The guard reads the words of a command. A script that commits inside, `cd` into another repository in the same command, and an alias of git are not seen.
- What `ask` does in the mode that skips every permission is not described by Claude Code and was not tried.
- The card of such a commit says "wants to commit" and does not name the file. The reason stands in the terminal.
- A value shorter than 8 characters, encoded or cut into parts is not recognised.
