## Changelog

- Continue separately, in the menu of a message: a new session with the same conversation up to there, in the same folder or in a worktree of its own. The first session stays as it is.
- An active goal has a way back to the files as they were before it.

## Progress

- 2026-12-26. **A conversation goes on in a session of its own** (`cockpit/slots/forking.rs`, door `Part::Fork`). Claude Code makes the copy, Usta writes nothing into its files: `claude -p '/goal clear' --resume <id> --fork-session --session-id <new>`, with `--resume-session-at <answer>` for an earlier message. No model is called. Then the new session starts as every resumed one, with `--resume <new>`.
- **Why `/goal clear`:** a goal of a session that is closed comes along with `--fork-session` (seen on 2.1.358: the copy said "Goal cleared: …"). The file of the original did not change by one byte, so its goal stays.
- Seen live on 2.1.358 with Haiku in a scratch repository: a copy cut at the first message knows its word and not the second message; made from another worktree of the repository it runs there; the original has the same hash before and after.
- The place in the conversation is found in the transcript by the words and the time of the next message (`ade_bridge::answer_before`). When it is not there, for example after `/clear`, nothing starts and Usta says so. Nothing is guessed.
- `StoreAsk::Fork` copies the rows of the chat with ids of their own (`EventId::derived`), so nothing of the copy shows in the original. What the original had spent is not counted again. An older host does not know this ask: then the chat of the copy begins empty and says so.
- In a worktree of its own the copy begins at the commit of the original and takes its uncommitted files along (`ade_git::bring_edits`), but only when it goes on from the last message: the files of an earlier moment are not known. A file that cannot be put does not stop the others, is left as the commit has it, and is counted among those that stayed. What stayed is told in a line. A session that already has a worktree always gets a new one.
- Text from strangers in the conversation is remembered for the copy too, so the guard asks there as in the first one.
- The menu asks for the copy only after it has closed: with the keyboard still in the menu Usta would take the person for gone elsewhere and leave the new session in the background. A test of the menu found it.
- No checkpoint of its own for a goal: `/goal` fires `UserPromptSubmit`, so the point is taken already. The goal card got the sign that leads to it.

## Design

- The menu of a message has "Continue separately" and, in a repository, "Separately, in a worktree of its own". Neither is a sign in the margin: two signs there are enough.
- The goal card has the sign of going back (`Undo2`) before Status, only while there is a point to go to.
