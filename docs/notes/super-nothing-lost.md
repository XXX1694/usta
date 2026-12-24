## Changelog

- A worktree that holds files git ignores is not removed silently any more, neither after 14 days nor by Remove unused. Usta shows the files and asks: move them out, delete them, or leave everything as it is.

## Progress

- 2026-12-25. **A worktree goes only when nothing in it is lost** (`ade-git/src/only_here/`, `collect.rs`). One function decides whose an ignored file is (`Sieve::is_replaceable`): what a build makes or fetches (`only_here/made.rs`), what Usta brought and nobody touched since (`only_here/brought.rs`), what the project folder has with the same bytes. Everything unknown belongs to a person. A repository inside counts as one thing.
- A build folder is known by its name only where git itself ignores it (`target`, `build`, `dist`). Inside a folder of a person only names that can mean nothing else are skipped (`node_modules`, `.venv`, `__pycache__`), so `data/out/results.csv` is his. `out` and `vendor` belong to him too unless a sign of their tool stands beside them (`next.config.*`, `composer.json`, `go.mod`, `Gemfile`). The question names in one line which build folders are deleted. A repository inside a build folder, at whatever depth the folder lies, holds the worktree when it has work nobody else has: not committed, or on no branch and no tag of a server.
- **A free worktree is not taken again when that would cost a file** (`recycle::would_lose`): an edit git was told not to see, an ignored file where the next branch brings one of the same name, a new `.gitignore` that hides files of a person. The next session gets another worktree, or the words that none is free and why (`GitError::PoolKeeps`), which stay on the page as long as it is so.
- A worktree with a hidden edit stays with its session (`Slot::keeps_only_saved_work`), so the session can come back to it.
- A folder of the pool without `.git` is shown with its files like a worktree. It goes by itself only when everything in it stands in the project with the same bytes.
- The points to go back to move with the patches into the project (`checkpoint/heirs.rs`), where they live out their seven days.
- What Usta clones into a new worktree is written down beside the lease, `slot-N.brought.json`: the folder and the moments before and after the copying. A file whose `ctime` lies between them is untouched since. A clone keeps the birth and the modification time of its source, so neither of those would tell. N-09 adds its files with their hashes to the same record.
- Before it looks, Usta takes its hooks out of an unused worktree. What is left in `.claude/settings.local.json` then (a permission the person gave for good) is the person's.
- Files moved out lie in `kept/<branch> <date>` beside the worktrees and stand on the Worktrees tab under Moved out as long as they exist. They are renamed, not copied; a worktree inside one is repaired by git.
- An answer counts only for what the person saw: when the list is another one by then, nothing is removed.
- An edit hidden with `assume-unchanged` or `skip-worktree` keeps a worktree like any other edit. The patches kept for an undo outlive the worktree: they move to `.git/usta/reverted` of the project.

## Design

- `dialogs::decide(Decision { title, answer, grave }, body, …)`: a question with two ways to say yes, the kind one is the solid button and the grave one a red word beside it; Cancel stays at the end of the line. The body may hold a list.
- A list in a question (`project/left_behind.rs`): rows of `ROW_SM`, the name in body, the folder or the count of files in meta, the size at the right end. Six and a half rows show, so one sees that it goes on; the list is a stop of the keyboard then and ↑ ↓ roll it. Files that look private stand first.
- The Worktrees tab: "320 files only here" is the state of a free worktree, Remove… beside it opens the question.
