# Back to here

Every message leads back to the files as they were before it. A list shows first what would change, what the person changed stays, and one undo takes it back.

## Sub-features

- `back-list`: shows restored, deleted, brought back and kept files before anything moves. What stays as it is stands under the list and never scrolls away; in a low window it is one line with the names, whose tooltip says why each stays, and a press on them unfolds it. A list that goes on ends with a whole row and says `More files below`. When nothing has changed since, the title says so and asks nothing.
- `back-mine`: leaves what the person wrote, or undoes it too: the button says so (`Go back, undo mine too`, `Undo my edits` when only the person wrote).
- `back-undo`: one `Undo` brings everything back.
- `back-since`: says what else was done since then: a commit, a push, a changed database.
- `back-goal`: an active goal leads back to before it.

## How to get to it (user POV)

- The sign beside the hour of a message, or `Go back to <hour>…` in the palette (type `undo`), where the messages have a section of their own, `Go back`.

## Driving it with the driver

One picture: `scripts/play.sh feature go-back`.

Preconditions:

- Scene `return`; `return-busy` for an agent at work.

Steps:

- **Look.** Play `scripts/shots/back-all.txt`. The list `id:back-list` names every file and nothing has moved.
- **Go.** Play `scripts/shots/back-went.txt`. The chat says that the files are back; the line above the box says how many edits of the person are kept, with `Undo the return` beside it, or the button alone when there were none.
- **At work.** Play `scripts/shots/back-busy.txt`. The way back is shut and says why.

## Gotchas

- Files that git ignores are neither kept nor brought back.
- The conversation stays as it is, only files go back.
- Without git there is nothing to go back to, and the message says so.
- In a project Usta was taken out of (`Settings` > `Projects` > `Remove…`) no message offers it, and the hour of the message says that the files are not kept and that `Connect Usta again` keeps them from the next message on. See `project-out` in `projects.md`.
- Another session in the same folder: while it is at work nothing goes back and the message says so. When it is asked something while the files of the folder go back, its agent is told to change no file until that is over; when the way back has not begun yet, it does not begin and the message says that another session is at work.
- While the files of a folder go back, a command, an edit of a file and a tool of a server of others do not run for any agent in that folder, the agent of the session that goes back included: the step says `Not allowed`, and the agent is told to make the call again in a moment and to read its files again. Reading and searching ask no guard and go on. A yes the person gave earlier lifts none of this: an agent of another make whose call was allowed in the window, and an agent over ACP that writes the change it was just allowed, are told the same. A call that came first counts as work: the way back does not begin and says that another session is at work. A way back that broke down half way is over: the folder is open to calls again.
