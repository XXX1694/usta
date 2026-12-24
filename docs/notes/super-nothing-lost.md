## Changelog

- A worktree that holds files git ignores is not removed silently any more, neither after 14 days nor by Remove unused. Usta shows the files and asks: move them out, delete them, or leave everything as it is.

## Progress

- 2026-12-25. **A worktree goes only when nothing in it is lost** (`ade-git/src/only_here/`, `collect.rs`). One function decides whose an ignored file is (`Sieve::is_replaceable`): what a build makes or fetches (`only_here/made.rs`, folders by name and only when git ignores them whole), what Usta brought and nobody touched since (`only_here/brought.rs`), what the project folder has with the same bytes. Everything unknown belongs to a person. A repository inside counts as one thing.
- What Usta clones into a new worktree is written down beside the lease, `slot-N.brought.json`: the folder and the moments before and after the copying. A file whose `ctime` lies between them is untouched since. A clone keeps the birth and the modification time of its source, so neither of those would tell. N-09 adds its files with their hashes to the same record.
- Before it looks, Usta takes its hooks out of an unused worktree. What is left in `.claude/settings.local.json` then (a permission the person gave for good) is the person's.
- Files moved out lie in `kept/<branch> <date>` beside the worktrees and stand on the Worktrees tab under Moved out as long as they exist. They are renamed, not copied; a worktree inside one is repaired by git.
- An answer counts only for what the person saw: when the list is another one by then, nothing is removed.
- An edit hidden with `assume-unchanged` or `skip-worktree` keeps a worktree like any other edit. The patches kept for an undo outlive the worktree: they move to `.git/usta/reverted` of the project.

## Design

- `dialogs::decide(Decision { title, answer, grave }, body, …)`: a question with two ways to say yes, the kind one is the solid button and the grave one a red word beside it; Cancel stays at the end of the line. The body may hold a list.
- A list in a question (`project/left_behind.rs`): rows of `ROW_SM`, the name in body, the folder or the count of files in meta, the size at the right end. Six and a half rows show, so one sees that it goes on; the list is a stop of the keyboard then and ↑ ↓ roll it. Files that look private stand first.
- The Worktrees tab: "320 files only here" is the state of a free worktree, Remove… beside it opens the question.
