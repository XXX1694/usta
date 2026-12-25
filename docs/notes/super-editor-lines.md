## Progress

- 2026-12-25. Without a server the editor moves, doubles, removes and comments lines, chooses the next or every same word (`editor::{lines,remark,same}`, pure), finds and replaces in the open file (`editor::find`, the same engine as the project search, so letters of any alphabet are met in any case), and marks what changed since the last commit (`ade_git::{committed_text,line_changes}`, `editor::gutter`). A click on a mark shows what was there and puts it back.
- Commands that need an open file are in the palette only while there is one.

## Design

- Marks of git stand between the number and the text: new a solid bar, changed a dashed grey one, removed a red tooth between two lines. The form differs, the colour only helps.
- ⌘F opens a line of 32 above the text: the words, «2 of 9», `Aa`, `ab`, `.*`, before and after. Found places are grey, the current one brighter: the accent stays with the cursor. Escape closes it and leaves the place chosen.
