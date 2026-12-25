## Changelog

- What you write in the folder while a merge is being checked stays, also when the check does not hear at once that the merge was stopped.
- Two merges that begin in the same moment no longer get in each other's way right after an update of Usta.

## Progress

- 2026-12-25. **A check that was stopped went on to its `git reset --hard`** (`ade-git/src/limit.rs`). Somebody put the files back and wrote their own while a check hid the merge; Usta saw it in time and sent the interrupt to everything the check had started. A shell that waits for a program does not end by that interrupt when the program ends in another way than by it: the program had just finished, or it hears the interrupt itself and leaves with a code, as `npm` and `node` do. Then the shell goes on with the next line, and Usta gave it five seconds. The next line of such a check is `git reset --hard`, and the work was gone. Now, when somebody else worked in the folder (`Ended::Disturbed`), nothing the check started runs one more step: git is held, the gits of the check get SIGTERM, so they take their locks away, all the rest gets SIGKILL, and it is looked again until nobody new is there. Only then git itself is told to end.
  - What the check hid stays in `git stash list`, as before.
  - The limit of ten minutes and a stopped commit are as they were: first the interrupt, so a hook can put back what it moved away, five seconds later a kill. There nobody else has worked in the folder.
  - `checks_that_stash::a_check_that_is_stopped_does_not_go_on_to_its_reset` makes it certain: its tests hear the interrupt, wait until the work is written and leave with a code.
- **Two merges that began at once shared one draft of the gate** (`ade-git/src/join/gate.rs`). The script that stands before the hooks is written once for this Mac, beside its place, and then moved there. The draft was named after the process alone. Two merges in two projects, the first after an update of Usta or after macOS had cleared its temporary folder, wrote the same draft: one moved it away, the other ended with "No such file or directory". Worse, the second could empty the script the first already used, and an empty hook lets everything pass. Each draft has its own name now. `join::gate::tests::merges_that_begin_at_once_all_get_a_whole_gate` makes it certain.
- The tests of `checks_that_stash.rs` count the rounds of a check from the moment the work is written, so a slow Mac cannot put the work behind the end of the check.
