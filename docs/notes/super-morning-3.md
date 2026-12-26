## Changelog

### Fixed

- "Tests passed" no longer stands over files that changed after the commit those tests belong to. The session itself keeps saying that its own work is checked.
- A change that was put aside with `git stash` and taken back belongs to its session again.

## Progress

- `Cockpit::evidence_over_the_files` answers for what lies uncommitted in the folder, `evidence_of` answers for the work of the session. The first is silent when the session has handed all in, or when its proof was read as of its commit (`Proof::is_committed`, never written to disk). The second reason covers a session that changes files by commands only: nobody knows its edits one by one.
- An edit that git stopped showing without a commit remembers when it went (`Edit::went_at`). It comes back with the file, unless another session has edited that file since.
