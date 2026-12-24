## Changelog

- A merge that somebody took back while the checks of the project ran is never made, however quickly the check ends.
- A file that git ignores is not written over when Usta takes a refused merge back.

## Progress

- 2026-12-25. **A merge arrives in one step** (`ade-git/src/join.rs`, `join/`). Both gaps of Known issues are closed ("A merge can be made although somebody put the server's files back a moment before", "A file that git ignores can be overwritten in a gap of milliseconds"); take the two entries out. Usta makes the merge commit itself from the tree `git merge-tree` told.
  - A project without `pre-merge-commit`, `prepare-commit-msg` and `commit-msg`: the finished commit comes in with `git merge --ff-only --no-overwrite-ignore`. Git moves the files, the index and the branch in one command or does nothing. There is nothing to take back.
  - A project with one of them (`join/checked.rs`): the files come into the folder, the hooks run through `git hook run` with what git itself gives them, and only then the branch moves, under a held `index.lock`, after a last look that the merge still stands there. `git merge` could not do that: it commits what it computed before the hooks.
  - Files that appear (`join/shift.rs`) are written by `checkout-index` without `--force`, which never opens a file that exists. `read-tree -u` writes over ignored ones.
- **Why not a merge in a temporary worktree**, as first proposed: the checks of a project live from what git does not carry. Tried with a Husky-like setup (`core.hooksPath=.husky/_`, an ignored folder): in a fresh worktree the hook silently does not run at all, and with an absolute path to it the check fails because `node_modules` is not there. It would also check out the whole repository for every merge.
- A merge is compared with the one `git merge` makes (tree, parents, message, reflog, `ORIG_HEAD`), and so is what the hooks see (`tests/all/merged_like_git.rs`). Signed merges, `commit.gpgSign` with an ssh key, files with a clean and smudge filter (the way of Git LFS) and a sparse checkout have a test each. 30 000 files, 400 of them in the merge: 0.6 to 0.8 s without hooks, 0.95 s with one, the fetch included.
- Git older than 2.38 has no `merge-tree --write-tree`. There the old way stays (`git merge`), with both gaps.
