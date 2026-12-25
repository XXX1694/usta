## Changelog

- Two sessions that change the same lines are told on Home before the merge, in one quiet line: “Pay” and “Profile” edit theme.dart, 2 places will collide. Open both side by side, or put a note into both message boxes; you send it.
- Two sessions at work in one folder are told at once.
- In Changes, a file that another session edits too has a small sign beside its name.

## Progress

- What a copy holds is git's own: commits after it left the trunk and what `git status` lists, so edits by `sed` or a formatter count. The events of the tools are used only for two sessions in one folder, where git cannot tell them apart.
- Two copies are compared only when they share a file. Then `ade_git::Trial` merges them for real with `git merge-tree`, with an index and an object folder of its own in the temporary folder: nothing is written into the repository, no hook runs. The places are the conflict marks git writes.
- What the trunk brought is taken off: a conflict with a newer `main` is not blamed on the other session.
- The result is kept as long as the shared files stand as they were, so an agent that edits other files costs no merge.
- Locks and generated files (by name, or `linguist-generated`) are told only when they collide.
- Known: work on the trunk itself is counted from where Usta first saw the folder; two clones of one repository are not compared.

## Design

- The line stands between the questions and the first section of Home, `ROW_LG`, all of it in `ink.quiet`, with a sign in the lane and a chevron after the words. It opens in place: files with their places, then Warn both, Open both, Hide. At most two lines, the rest under "3 more". No amber: nobody waits for an answer.
- The same file in other places is never on Home, only the sign `UsersRound` in the head of a file, with its words in the tooltip.
