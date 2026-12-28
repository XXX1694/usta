## Changelog

- A task of the queue that waits for a copy of its project says so: it needs a free copy, and the copies are taken until you look at tasks that ended. Before, it said that 15 GB must be free on the Mac, also when the disk had room and twelve copies were held.
- A task that found no free copy when it began ends with "No copy of the project was free." Before, it said that no room was left on the Mac.
- A row no longer says "Answered, no files changed" over work that went into a stash while Usta was looking at the folder. A look during which a stash came, or during which git was still writing the files, is not taken as proof that an edit was thrown away; the row stays "Finished, not checked".

## Progress

- Branch `super/backlog-walk-leftovers`: what an agent can do alone of Б-41. Each point of the item was held against the code first.
- **The words of a task that waits for a copy.** The host gives one reason, `NoSpace`, for a full disk and for twelve held copies, and the version before reads that column, so no new variant. The window now tells the two apart from what it knows (`ade-ui`, `queue/copies.rs`): it counts the copies the tasks of the project hold, a follower with its owner, and at twelve says that a copy is needed. The number is one constant for the host and the window (`ade_core::MOST_COPIES`; the host had it twice). Tests: `queue::copies::tests::a_task_that_waits_for_a_copy_says_so_and_not_that_the_disk_is_full` (red with the words as on `beta`), `…only_copies_of_the_same_project_that_were_made_are_counted` (red with each of five rules taken out: another project, a copy still being made, a task that never began, the main folder, a follower counted beside its owner).
  - Known: the host counts by the slots of sessions, the window by tasks. Beside a task whose copy is just being made the window may name the disk where the copies are the reason. Only the host can say it exactly; that needs a column of its own and so a new schema.
  - `NoSpace` on a task that failed comes from the pool only (`queue/begin.rs`, `not_ready`: `PoolFull`, `PoolKeeps`), never from the disk, so its words now speak of copies.
  - Whether the limit of the project should hold for the queue is still the owner's to decide, the item says how.
- **A stash that comes while git is looked at.** The window read the stash and the way of `HEAD` first and the files after. A stash made in between was either not seen at all, and an edit that had just gone was called thrown away, or it was remembered as one that had been there before. The stash and the way of `HEAD` are now read a second time after the files (`ade_git::Elsewhere::after_the_files`, called from `GitView::read`); a look during which they changed, or at whose end git holds the lock of its index, says that it does not know where `HEAD` went, which both sides already take as "not known". Tests: `ade-git` `elsewhere::a_look_during_which_a_stash_was_made_does_not_say_where_the_edit_went`, `…a_look_while_git_writes_the_files_does_not_say_where_the_edit_went`, `ade-ui` `cockpit::git::view::tests::a_look_while_git_writes_the_files_does_not_know_where_an_edit_went`. Mutants: the second look believed whatever it finds, both red; the lock not looked at, the second red; a change not noticed, the first red; the window without the second look, as on `beta`, the third red.
  - Left: a look that fits wholly between the two steps of one `git stash`; not measured how often. And the disputed case of the item (`stash`, a look, `stash apply`, a look, `checkout -- file`).
  - The price: an edit the person threw away while a look was unsteady stays "Finished, not checked" until the next turn. The map says so.
- **Not done, and why.**
  - Deleted or only hidden (a new file that left the sight of git): looked into and left. The item proposes to ask the disk whether the file still lies there. A new file the person renamed is gone from the disk as well, and its work lives on under a name the session does not know; the row would say "Answered, no files changed" over living work. It needs, beside the look at the disk, that no new file appeared in the same look. The item says so now.
  - The line of work without a pointer over it: a question of the look, belongs to the islands.
  - The row that "Working" holds for five seconds: a question to the owner.
  - The reading of the last turns at the start: what is missing is a measurement in a real window with a cold disk, which an agent does not open.
  - The walk itself (a second task of the night, a red check, ⌘Q with a queue) was not walked here.
- Known issue that went, for whoever releases: "A task of the queue that waits because the twelve copies of its project are taken says `needs 15 GB free on this Mac`."
- New in Kazakh, for a reader: `queue.no_copy_yet`; changed: `queue.no_space`.

## Design

- **`ade_core::MOST_COPIES`**: how many copies of one project the queue holds at most. The pool of the queue, the look of the queue at a waiting task and the words of the window read it from there.
- **An unsteady look knows nothing about elsewhere** (`Elsewhere::after_the_files`). It keeps the stash it read and forgets where `HEAD` went; `took_nothing_since` already answers no for that, in both directions, so no caller had to learn a new state.
