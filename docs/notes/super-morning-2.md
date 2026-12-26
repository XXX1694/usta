## Changelog

### Changed

- "Not saved yet" over a file offers Save beside Discard. A file with text that is not saved has a dot in Files, and Home says so in one line that leads to it.
- A finished task says who ran the checks: "Claude ran the tests" when only Claude did, and "checked" counts only what Usta checked itself.

### Fixed

- "Works here too" names only a session that is working, not one that finished an hour ago.
- "Another agent changes the same files" is said only while both changes wait for a commit. After a commit the next one gets its message again and Commit can be pressed.
- "Committed" stands only in the session whose commit it is. Another session of the same folder says how many commits are not sent.
- A session that has committed keeps "Ready, tests passed" when somebody else changes the folder after it.
- What is already merged is not said to collide any more.
- "All 1 are done and checked" is now "1 is done and checked".

## Progress

- `Sharing` (`cockpit/sharing/edits.rs`) knows for every file a session edited whether the change still waits for a commit: it lands when git shows the file clean after a commit, or when it was taken back. After a restart the time of the last commit decides, and only if somebody else changed the file after it. "Mixed", "works here", the message of a commit, the line of a session and Home all ask this one rule.
- `ade_bridge::proof_of_its_work` reads a proof as of the commit that took all of its files along; `latest_proof` is as strict as before and serves worktrees.
- Who made a commit is asked from the commits Usta made and from the git commands the agents ran, also those of before the restart. An unknown maker counts as one's own, as before.
- A branch that is in its base, or whose PR is merged at the very commit that stands in the worktree, is left out of the comparison of worktrees.
- The fifth session of the evening was not cut off by a limit of rows: Usta had ended it, so it went to "earlier". Since it is let go instead (super/morning-1), it stays where it was, and no "1 more" is needed.

## Design

- One dot, in the ink of the text, marks a file with unsaved text: in the tab, in Files, and on a closed folder that holds it.
- Home has one quiet line for unsaved text, above the collisions. It is not amber: nothing waits for an answer.
