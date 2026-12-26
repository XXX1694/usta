# Continue separately

A second session with the same conversation up to one message. The first one knows nothing of it.

## Sub-features

- `fork-here`: goes on from any message in the same folder.
- `fork-worktree`: goes on in a worktree of its own, with the edits nobody committed.

## How to get to it (user POV)

- The menu of a message: `Continue separately` or `Separately, in a worktree of its own`.
- `Continue separately` in the palette takes the last message.

## Driving it with the driver

No picture: the copy of a conversation is made by Claude Code.

Preconditions:

- A real session with a conversation, `--data` and Claude Code. No scene holds it: the copy is made by Claude Code.

Steps:

- **Copy.** Choose the way in the menu of a message. A note says `Copying the conversation`, then a session `<name>, apart` stands in the list.

## Gotchas

- When Claude Code makes no copy, nothing starts and the words say so.
- The files of the project are shared unless a worktree was chosen.
