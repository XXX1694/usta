## Changelog

### Changed

- When a file of the folder is open with text that is not saved, Commit is called "Save and commit" and does both. "Finish the merge" does the same. Before a push, a PR and a merge one line names the file and offers Save.

### Fixed

- A commit no longer takes the file from the disk while other text stands on the screen, and "Tests passed" is not said over such a file.
- After a restart Usta knows whose changes are not committed without opening the sessions: the figures and Review stay on Home, a save by hand ages the change beside it and not a commit, and a collision names the session whose change is not committed.

## Progress

- `Cockpit::to_save_in` holds the unsaved files of a folder together with the `GitView` the person had before the eyes at the press. The files go through the usual save of the editor (`editor/page/saving.rs`). A refusal or a dispute opens the file with its reason, and nothing is committed. `git_act_on_saved` then replaces only the saved files in that view, so a change an agent makes in the meantime is still left out of the commit. A file that was staged whole, or settled in the merge, is staged again.
- A file belongs to the deepest git root that holds it, so a worktree inside a project does not count as the project.
- `Store::last_edits` gives the last edit of every file by session. `Cockpit::learns_the_edits` asks it once for each session of a shared folder, when git has been read there. Before that only the history of an opened session told of its edits.
- The folder of a session whose agent was let go is followed by git like any other.

## Design

- The name of a button says all that it does: "Save and commit". The file that is not saved is named in its tooltip, and in one quiet line with Save before a push or a merge.
