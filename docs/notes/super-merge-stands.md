## Changelog

- A merge no longer waits ten minutes when a check of the project itself runs `git reset`, `git stash` or `git commit`.

## Progress

- 2026-12-25. **A check that resets the project made Usta wait until the limit** (`ade-git/src/quiet.rs`). Git tells its hooks what it is doing (`GIT_REFLOG_ACTION="merge …"`), so a `git reset` made by a check writes a line into the log of HEAD that reads like the merge itself: "merge refs/remotes/origin/main: updating HEAD". Usually Usta saw first that the files had been put back. On a loaded Mac she saw both at one look, took the merge for done and stopped looking; the check went on for ten minutes. Now a line counts as the arrival only when it leads to a commit that holds the merged work, and a line that leads nowhere counts as nothing. The commit is read from the line and not from the branch: git writes the line a moment before the branch moves. Found by the full check at a load of 300; `merge_tries::a_reset_made_by_the_check_itself_…` makes it certain.
