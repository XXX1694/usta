## Changelog

- A project whose check hides the changes with `git stash` and gives them back can be merged from Usta.

## Progress

- 2026-12-25. **A check may hide the merge while it runs** (`ade-git/src/quiet.rs`, `join/gate.sh`). Many `pre-merge-commit` checks stash everything, test and pop it again; git lets such a merge through, Usta called it disturbed every time. Now Usta judges what stands when the check has ended. She tells the check from a person by the log of HEAD: git gives its hooks `GIT_REFLOG_ACTION`, so a reset made by the check says "merge …", one from a terminal says "reset: …". A person's reset stops the merge at once, as before. When the files are put back without a word in the log (`git restore`, `git read-tree`), Usta waits 5 s for the word of the check and then stops the merge.
  - Only for `pre-merge-commit`. In `prepare-commit-msg` and `commit-msg` git itself fails after a stash, because it takes `MERGE_HEAD` away; Usta says so too. A check like lint-staged, which keeps the index, passed before and passes now in all three. `checks_that_stash.rs` compares each with what `git merge` does.
- **A question git could not answer decides nothing** (`quiet.rs`). When `git merge-base` or `git diff-index` could not be started on a loaded Mac, that counted as "the merge has not come", and a finished merge was stopped in its `post-merge` hook. Now Usta asks again at the next look.

## Known issues

- A check that resets the project and then hangs is stopped only by the limit of ten minutes, like every check that hangs.
