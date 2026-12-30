## Changelog

- A look at a folder while its stash is younger than two seconds does not say where an edit went: the row stays `Finished, not checked` instead of `Answered, no files changed` over work that may still be mid-flight into the stash.
- A new file that left the sight of git and left the disk, with no other new file appearing in the same look, says `Answered, no files changed`. A new file that was only hidden, or renamed to a name the session does not know, stays `Finished, not checked`.

## Progress

- Branch `cursor/b41-walk-leftovers-b26f`: the two leftovers of Б-41 an agent can close alone, held against the code of `beta` after 0.12.0 and the notes of `super/backlog-walk-leftovers`.
- **A young stash.** `Elsewhere::after_the_files` in `ade-git` marks a look unsteady when the tip of `refs/stash` was made less than two seconds ago (`ade_core::time::now`), even when the stash id did not move during the look and git holds no lock. That closes the look that fits wholly inside one `git stash`. `Elsewhere` lives in `crates/ade-git/src/elsewhere.rs`. Tests: `elsewhere::a_look_while_the_stash_is_young_does_not_say_where_the_edit_went`; the older look-during-stash test ages the stash with a held clock before the steady look.
- **Deleted or only hidden.** The background git read takes the new files of the last look, and for those that git no longer shows it asks the disk. `Seen::went_nowhere` lets a former new file count as thrown away only when it is gone from the disk and no new untracked path appeared in this look (so a rename stays `Finished, not checked`). Tests: `looked::an_edit_went_nowhere_only_when_nothing_could_have_taken_it`; window `edit_out_of_sight::a_new_file_deleted_by_hand_holds_no_change`, `…a_new_file_renamed_by_hand_is_not_taken_for_undone`; the hidden-file test stays.
- **Left for the owner or another item.** The line of work without a pointer (islands). Whether the project limit holds for the queue. Whether "Working" should hold a row that stopped working. The disputed stash / apply / checkout. A measure of reading the last turns at start in a real window with a cold disk. The walk itself (a second task of the night, a red check, ⌘Q with a queue).

## Design

- **`Elsewhere` in `ade-git/elsewhere.rs`:** one place for the stash, the way of `HEAD`, the second reading after the files, the young-stash rule and the lock of this copy.
- **`Looked`:** carries `gone_from_disk` and `a_new_file_appeared` from the background read and the previous view, so the window never stats on the GPUI thread.
