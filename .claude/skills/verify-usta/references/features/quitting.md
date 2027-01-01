# Quitting and shutting down

Leaving never loses work in silence. Usta asks when an agent, a file, a commit or a queue would suffer, and can leave the agents at work without its window.

## Sub-features

- `quit-asks`: asks the same from the keys, the menu, the window and the Dock.
- `quit-goes-on`: leaves the agents and the queue at work without the window. A task of the queue counts from its start to its check, also when nobody opened its session here.
- `quit-system`: makes a logout, a restart and a shutdown wait for the answer.
- `quit-git`: waits for a commit, a merge or a push that is being made.
- `quit-unsaved`: asks about an unsaved private file, other texts are kept by themselves.
- `quit-limit`: asks also when only a task that waits for the limit is left.

## How to get to it (user POV)

- `cmd-q`, `cmd-w`, the red button, `Quit` in the Dock, a logout of macOS.

## Driving it with the driver

One picture: `scripts/play.sh feature quitting`.

Preconditions:

- Scene `queue` for work, `morning` for a question that waits.

Steps:

- **At work.** Play `scripts/shots/quit-works.txt`. The question offers to leave them working or to stop all.
- **Waiting.** Play `scripts/shots/quit-asks.txt`. The words name what waits.
- **Stay.** `key escape`. The window stands as before.

## Gotchas

- In the demo a yes really closes the window and ends the script.
- A queue at work is walked by `scripts/as-a-person.py <program> <pictures> night`: two tasks, a red check, `cmd-q` with a queue, and the window again.
- A window folded into the Dock comes up with the question, by the menu and its keys as by the Dock and the system.
- A logout and the Dock cannot be driven. The tests send the events of AppKit instead.
- With `USTA_HOST=0` agents live in the window and stop with it, and the words of the question change.
- While agents work without the window, a sign in the menu bar stands for them: [menu-bar](menu-bar.md).
