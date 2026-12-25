## Progress

- 2026-12-25. The dispute with an agent about the same lines is settled in the text itself (C-05). `editor::settle` is the pure part: the places, a choice, what stays open. `document::contest` keeps the dispute: places go with every letter, 120 ms after the last one the three versions are met again, a choice that changed the text can be taken back with ⌘Z and the dispute stands as it was. ⌘S does not write while a place is open.
- The version of the other side stands on blank rows of the kit (`Spacer`) under the lines of the person: `editor::beside` lays the block over them in the same frame, from the fresh bounds of the row, so it neither lags behind a scroll nor covers a letter. The rows do not move the line of the cursor (`document::rooms`). Someone who types gets the block after 400 ms of quiet.
- `Basis::meets` says what the agent wrote over: when a line is as it was before the save, the page shows the lost lines at once and offers them back; when he wrote it anew, one quiet line with «Show» says so.
- What was not taken is put aside for 7 days (`Basis::puts_aside`).

## Design

- A dispute has an amber dot, on the tab and in the line, and no button in turquoise: Usta does not know who is right. The block: `card`, the bar of the agent in turquoise, that of a lost save quiet, a caption, the lines, «Mine · From Claude · Both». After the first letter in the place «Mine» reads «Keep this». More than 24 lines are folded to 12.
- F8 and ⇧F8 walk the places, ⌥1 ⌥2 ⌥3 answer where the cursor stands; elsewhere these keys type what they always did.
