# super/bar

## Changelog

- A status bar at the bottom of the window, 24 points high. On the left where you are: the branch with what is not pushed and what is new on the server, the edits, the checks, the PR, the context. On the right the machine: services, the port of the app, the queue, who works and who needs you, the limits of the plan, the version.
- Every cell is a button: a click opens its place, the tooltip says the rest. F6 leads into the bar from anywhere but a terminal, the arrows walk it, Enter opens, Esc goes back.
- What failed or waits for you is bright, everything else is quiet. In a narrow window the least important cells leave first; what failed, who waits, the limit and the version always stay.
- A new version of Usta is offered in the bar: the feather falls into its cell once, "Update to 0.7.1" does it at once, a right click says what is new or puts it off.
- Settings moved to the gear in the left corner of the bar, it is bright while Settings are open. The sidebar has no foot any more, so more sessions fit.
- The bar can be hidden with a right click, in the palette and in Settings, Look. A fault of the app shows itself even then.

## Progress

- `ade-ui/src/bar/`: `facts` reads the cockpit, `told` turns facts into cells (a pure function, a test for each cell in both languages), `fit` lets cells leave by `Turn`, `rooms` moves their widths, `face` draws, `acts` and `keys` answer, `pop` holds the three popovers.
- The bar is a view of its own and is kept (`kept::still`): it compares the words of its cells, not its facts, and redraws only when a word changed (`bar::the_bar_is_drawn_only_when_its_own_fact_changes`). At rest it asks for no frame (`bar::a_bar_at_rest_asks_for_no_frame`).
- Edits are counted once a second at most, the figures would never stand still while an agent writes.
- Services are told only while somebody watches them. The view of the services now goes on watching when its tab is left, as long as a chat of the same project is open and the bar is there; on Home it stops. Before Services were opened once in a project the bar says nothing of them: it starts no Docker by itself.
- "No connection to Claude" comes from a session that is open and offline (`Cockpit::is_offline`), it goes with the notice of that session.
- The entry for the editor is `Bar::reads(Some(Reading { server, errors, first_error, line, column }))`; clicks come back as `bar::Asks::{NextError, GoToLine}`. No cell is shown until somebody calls it.
- `USTA_STAGE_BAR=ahead,passed/failed/newer` puts the states on the stage of the demo for pictures, a slash waits four seconds.

## Design

- **The status bar** (`bar/`, `tokens/bar.rs`): 24 high with its hairline, the ground of the page, `type_meta` in quiet ink with tabular figures, 12 at the edges, 8 on both sides of a cell, no dividers. Two groups with at least 24 between them.
- Bright is only what waits for the person, what failed and what has just changed (600 ms, then it fades). The one amber dot stands before "1 needs you", and only when somebody else than the open chat waits: the card in the chat has its own amber. Red is only a cross. There is no green and no turquoise in the bar.
- A cell comes and goes by its width on the common spring, its words follow after 90 ms. Another chat, another page and another width of the window move nothing.
- Figures roll (`figures`), a changed word comes from 4 px below on its place. "3 files" becoming "5 files" is a figure, not a changed word.
- The order in which cells leave is `Turn`. The branch gives its letters down to 160 before the first cell leaves and down to 72 only when nothing else can leave; its arrows are never cut.
- A popover of a cell is 320 wide, 8 above the bar, on its cell, without a cross; Esc or a click beside it closes it. Only a fault of the app, the checks and the context have one, every other cell leads to its place.
- The foot of the sidebar, the strip of faults over the bottom and "2 need you" in the head of the sidebar are gone while the bar is there.
