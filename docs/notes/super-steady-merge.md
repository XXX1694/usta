## Changelog

- A merge somebody begins while Usta waits for a check of the project always keeps its own commit.
- After a merge that Usta had to stop, git never again refuses with "File exists" because of a lock left behind.
- A commit you make in the very moment Usta takes a merge back is no longer refused.

## Progress

- 2026-12-25. **Two failures of the full check, both of the product** (`ade-git`).
  - **A look at the index held it.** `git write-tree` takes `index.lock` for a moment, and Usta asked it right when somebody took the merge back and went on working: their `git add` was refused. Usta asks a copy of the index now (`undo.rs`, `staged`).
  - **A stopped git left its locks.** Usta killed git at once (SIGKILL) when somebody else changed the repository, and git had no time to take its locks away: `HEAD.lock` and `refs/heads/main.lock` stayed when that was while the branch moved, and every later merge, commit and switch was refused until somebody deleted them by hand. Now git alone hears SIGINT first and cleans up after itself, then what it started hears it, and only what does not end in time is killed (`limit.rs`, `stop`).
  - **What is left all the same goes** (`leftover.rs`): the locks of this worktree and of its branch that were born during the merge, are two seconds old, and only when no git has its folder in any worktree of the project (asked from macOS). Usta waits up to 5 s for that.
  - **A check that refuses wrote over the merge of somebody else.** Git answers a refusal of `pre-merge-commit` or `commit-msg` by writing `MERGE_HEAD` anew. When somebody had begun a merge of their own a moment before and Usta had not looked yet, their `MERGE_HEAD` named the wrong commit. The gate (`join/gate.sh`) now looks after every check: another merge stands, so git is stopped before it writes. For that it runs the check as a child and not in its own place; a hook that looks at its parent sees the gate there.
  - **A merge stopped while git wrote files left half of them.** The time limit and the Stop of the person did not look whether git was writing. They wait now until the index is free again (up to 60 s), so there is either nothing or a whole merge that can be taken back. Git stands still (SIGSTOP) while Usta looks, so it cannot begin to write between the look and the stop.
- **The tests of the pasteboard start their reader once before they count** (`ade-ui/tests/all/pasteboard.rs`). macOS checks a program that was just written when it starts for the first time; with sixty new files at once that took 20 to 38 s (F-03), and the reader has 10 s to start. In the app the reader is the program that already runs, so the limit stays.
- A lock older than the merge, or of a git that lives, is left alone and named: "Something else works with git here".

## Known issues

- A program that locks a repository without being called git and holds the lock for longer than two seconds, started while Usta stops a merge, would lose it. None such is known to us.
