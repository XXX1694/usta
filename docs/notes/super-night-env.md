## Changelog

- A new worktree says when `.env` and files like it stayed in the project, and brings them along when asked.

## Progress

- 2026-12-25. **The window about files that stay** (`cockpit/slots/along.rs`, `session/along.rs`). Git ignores `.env`, so a new worktree has none. Usta says so once for a project, above the message field of its first new worktree, with the names and never the contents.
  - "Bring them along" writes `.worktreeinclude` with these names, each one anchored to its place, and puts the files into this worktree at once (`Pool::brings_along`). A list that is there already is never touched. The person commits it.
  - "Not needed" is kept for the project on this Mac (`files-left/<project>` beside the approvals) and nobody asks again. The page of the project, tab Worktrees, still offers the files.
  - Files of a list that did not come (too big without APFS clones, a link out of the project, changed in the worktree) are named in the same place with the reason.
- Nothing is asked in a project that has the list, and nothing when no private file is ignored.

## Design

- The component of `session/notice`, with a quiet sign (`FileLock`). A notice about the agent itself goes first; the files wait under it.
- Page of the project, Worktrees: "Files that go along" with "Listed in .worktreeinclude" or the names and "Bring them along". Without such files the row is not there.
- Words that were not in the design: "Some files stayed in the project", "Got it", "These stay in the project: …", "… could not be brought along."

## Known issues

- "Bring them along" on the page of the project only writes the list. Worktrees that stand already get the files when they are given out again.
- An agent that was started before the files came does not know about them until it looks.
