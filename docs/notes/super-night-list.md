## Progress

- 2026-12-25. **The queue of the night has a screen** (behind `USTA_HOST`, `closed::Part::Host`). What the window knows of it is `Cockpit::state().queue()`, what it wants goes through `Cockpit::tells_the_queue`.
  - `ade-ui/src/queue/`: the words of every step and reason (`words.rs`), the one line under the title, the most important first (`head.rs`), with the bar of the plan and the button that belongs to it.
  - Home has a section Queue between Working and Ready (`home/queue.rs`): tasks that wait, are being prepared or wait for a limit. A task whose agent works is told once, as its session. Eight at once, the rest behind "more".
  - A task is moved with ⌥↑ and ⌥↓, taken out with ⌫ (ten seconds to take it back), changed with Enter.
  - `new_task/`: the form. Enter adds the task, empties the field and keeps the choices, so five tasks need no mouse. ⌘⇧N, "Add a task" on Home, the palette and the menu Session open it.

## Design

- The number of a task stands in the margin, its reason in a column of 260, its project on the right. Under 760 the reason and the project go below the name.
- The line under Queue is bright only when a person can do something about it.
- 2026-12-25. **The morning** (`queue/morning.rs`, `home/queue/over.rs`). A task that is over and not yet seen is a row under "While you were away", or under Ready when nobody was away: failed first, then not checked, checked, stopped, skipped. It says how it ended, the one thing worth knowing (a private file in a commit is bold), the time and the price. Its button marks it as seen. The host tells the mornings it keeps to every window that comes; before it told them only at the moment they were made.
- The sentence of Home counts the night: "Overnight 3 of 8 are done, 2 of them checked. One failed, …". "Overnight" is an absence of four hours that covers 03:00.
