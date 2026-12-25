## Progress

- A decision is a file in `.ade/decisions` of the project (`ade_project::decide`), with the session and the event it came from. A bookmark beside an answer of the agent and the command "Save as a decision…" open the form; the palette finds decisions by their words, Knowledge lists them and leads to the place in the chat.
- A decision made in a worktree is saved there and comes with the merge. `Cockpit::look_at_decisions` reads the project and the folders of its sessions.

## Design

- The bookmark of a kept answer stays in the margin; before that it shows only under the pointer.
