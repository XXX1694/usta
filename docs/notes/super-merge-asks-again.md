## Changelog

- A project whose check hides the changes with `git stash` and gives them back can be merged from Usta.

## Progress

- 2026-12-25. **A check may hide the merge while it runs, a person's hand stops it** (`ade-git/src/quiet.rs`, `join/gate.sh`). Many `pre-merge-commit` checks stash everything, test and pop it again; git lets such a merge through, Usta called it disturbed every time. The danger is the end of such a check: its `git reset --hard` writes over whatever a person did in the folder meanwhile. So the rule is: in doubt the merge is stopped and the files stay as they are.
  - **While the check has a stash of its own** (`refs/stash` is another one than when the merge began), Usta asks of every new index who wrote it. Git runs our `post-index-change` after each write of the check, and the gate notes the file (`usta/gate/own`, the inode). An index the check wrote is the check's business. Any other stops the merge at once, also when only some of the files were put back (`git checkout HEAD -- .` leaves the new ones). Excepted is an index with the same content: an editor that looks refreshes it.
  - A git of the check that still runs has 3 s to say that the write was its own; one that stays in the background does not hold the decision up.
  - **A person's `git reset` is final** (the log of HEAD says "reset: …", a check says "merge …"), also when the check gives the merge back before Usta looks.
  - Without a stash of its own a check may hide nothing, as before. In `prepare-commit-msg` and `commit-msg` git itself fails after a stash, because it takes `MERGE_HEAD` away. A check like lint-staged passes in all three. `checks_that_stash.rs` compares each with what `git merge` does.
- **A question git could not answer decides nothing.** When `git merge-base` or `git diff-index` could not be started on a loaded Mac, that counted as "the merge has not come", and a finished merge was stopped in its `post-merge` hook. Now Usta asks again at the next look.

## Known issues

- Somebody who writes the index in the few milliseconds between a write of the check and its note is taken for the check.
- An edit a person makes without touching the index while such a check runs is written over by the `git reset --hard` of the check itself, as with `git merge` in a terminal.
- A check that is stopped while it holds `index.lock` leaves the file behind. Usta then waits 2 s for the lock to go by itself and looks for about 0.4 s for a program that has it open, before it takes the lock away (`leftover.rs`). With the processor nearly taken away from it, clearing one took 15 s in one measurement.
