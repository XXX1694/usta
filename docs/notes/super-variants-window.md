## Progress

- 2026-12-26. **Variants in the window, behind the door `Part::Variants`.** New session has "Try it several ways…" under the agent: two to four lines, each with a model, an effort and what to do differently, a bar with what it takes of the plan, and what stands in the way (files that are not committed, too few free worktrees, too little space). The comparison is a page of the middle column, `CenterView::Variants`, columns with one row for each fact.
- A group is one line everywhere. `cockpit/ways.rs` keeps a face for every open group, a session with the name of the task that stands in the lists in place of its variants, so Home, the sidebar, the count of who needs you and the badge of the Dock count it once. Its tasks leave the lists of the queue. A click on the line opens the comparison, "Open the chat" the chat of one variant.
- Nothing on the page says who is better: every button is neutral, the order is the number, only a check that passed or failed has a colour.
- "Remove…" on a variant that could not leave by itself never deletes what only it has: commits no branch holds get a branch, the edits a keepsake, ignored and large files are moved out beside the worktrees.

## Design

- **Several ways** (`new_session/several*.rs`): the list takes the place of Runs in and Agent; one left folds back into the usual form with its hint in the task.
- **The comparison** (`variants/`): a grid of `variants::Grid`, names of `variants::NAMES` beside the columns while a column has `variants::LEAST` 220, else above them. The row of the answers stands at the bottom and does not scroll. The picture has its room from the first frame. ← → and 1 to 4 choose a column, Enter opens its chat; nothing is taken by a key alone.
