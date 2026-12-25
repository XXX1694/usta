## Changelog

- A project whose check hides the changes with `git stash` and gives them back can be merged from Usta.

## Progress

- 2026-12-25. **A check may hide the merge while it runs, a person's hand stops it** (`ade-git/src/quiet.rs`, `join/gate.sh`). Many `pre-merge-commit` checks stash everything, test and pop it again; git lets such a merge through, Usta called it disturbed every time. The danger is the end of such a check: its `git reset --hard` writes over whatever a person did in the folder meanwhile. So the rule is: in doubt the merge is stopped and the files stay as they are.
  - **While the check has a stash of its own** (`refs/stash` is another one than when the merge began), Usta asks of every new index who wrote it. Git runs our `post-index-change` after each write of the check, and the gate notes the file (`usta/gate/own`, the inode). An index the check wrote is the check's business. Any other stops the merge at once, also when only some of the files were put back (`git checkout HEAD -- .` leaves the new ones). Excepted is an index with the same content: an editor that looks refreshes it.
  - **The mark of the check covers nobody else.** A check that writes the index all the time (`git add` of every file, `git status`) put its mark on an index in which a person had already put the files back. So the content is asked too: when a file the merge brought is as before the merge again, the log of HEAD has to say "merge …" since the merge last stood whole. A `git stash` or `git reset --hard` of the check writes that word, `git restore` and `git checkout HEAD -- .` write none. Without it the merge is stopped.
  - The gits of the check that run when Usta first sees such an index have 3 s to end and say so; those that start later are not waited for.
  - **A person's `git reset` is final** (the log of HEAD says "reset: …", a check says "merge …"), also when the check gives the merge back before Usta looks.
  - Without a stash of its own a check may hide nothing, as before. In `prepare-commit-msg` and `commit-msg` git itself fails after a stash, because it takes `MERGE_HEAD` away. A check like lint-staged passes in all three. `checks_that_stash.rs` compares each with what `git merge` does.
- **A question git could not answer decides nothing.** When `git merge-base` or `git diff-index` could not be started on a loaded Mac, that counted as "the merge has not come", and a finished merge was stopped in its `post-merge` hook. Now Usta asks again at the next look.
- **Repeats under load run on GitHub** (`scripts/load.sh`, `load.yml`): so many copies of chosen tests at once beside two `yes` for each core, some rounds, and a count of what passed, what failed and which processes the tests left behind. Until the file is on beta GitHub starts it only for a push to a branch `load/**`; after that "Run workflow" takes the crate, the copies, the rounds and the tests.

## Known issues

- While such a check writes the index all the time, a change a person stages himself is taken for the check's, unless it puts a file of the merge back to what it was.
- Files put back in the moment the check begins its own `git reset --hard` are lost, as with `git merge` in a terminal: Usta needs a look to see them.
- A check with a stash that puts files of the merge back without a reset (`git stash push <paths>`, `git stash -p`, a formatter that undoes a change of spaces), or in a project without a log of HEAD (`core.logAllRefUpdates=false`), is taken for a disturbance. The files stay as they are.
- An edit a person makes without touching the index while such a check runs is written over by the `git reset --hard` of the check itself, as with `git merge` in a terminal.
- A check that is stopped while it holds `index.lock` leaves the file behind. Usta then waits 2 s for the lock to go by itself and looks for about 0.4 s for a program that has it open, before it takes the lock away (`leftover.rs`). With the processor nearly taken away from it, clearing one took 15 s in one measurement.
