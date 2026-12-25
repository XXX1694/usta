## Changelog

- After a merge that Usta had to stop, git never again refuses with "File exists" because of a lock left behind.
- A commit you make in the very moment Usta takes a merge back is no longer refused.

## Progress

- 2026-12-25. **Two failures of the full check, both of the product** (`ade-git`).
  - **A look at the index held it.** `git write-tree` takes `index.lock` for a moment, and Usta asked it right when somebody took the merge back and went on working: their `git add` was refused. Usta asks a copy of the index now (`undo.rs`, `staged`).
  - **A stopped git left its locks.** Usta killed git at once (SIGKILL) when somebody else changed the repository, and git had no time to take its locks away: `HEAD.lock` and `refs/heads/main.lock` stayed when that was while the branch moved, and every later merge, commit and switch was refused until somebody deleted them by hand. Now git alone hears SIGINT first and cleans up after itself, then what it started hears it, and only what does not end in time is killed (`limit.rs`, `stop`).
  - **What is left all the same goes** (`leftover.rs`): the locks of this worktree and of its branch that were born during the merge, are two seconds old, and only when no git has its folder in any worktree of the project (asked from macOS). Usta waits up to 5 s for that.
- A lock older than the merge, or of a git that lives, is left alone and named: "Something else works with git here".

## Known issues

- A program that locks a repository without being called git and holds the lock for longer than two seconds, started while Usta stops a merge, would lose it. None such is known to us.
