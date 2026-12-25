## Progress

- 2026-12-25. The fifth piece of the editor: the page «Code», behind the door `closed::Part::Code`, so nobody with a release sees it. ⌘E goes to the code and back to where the person was; ⌘S saves, ⌘W closes the tab and only without one the page, ⌘⇧] and ⌘⇧[ walk the tabs. Outside the code these keys mean what they meant.
- A key without a context counts as if it were bound at the deepest place, so a key of the window wins over one of a page around it. A page that wants ⌘W for itself has to name the place where the keyboard is (`CodePage || (CodePage > Input)`) and to be bound after the window; `>` is weaker than `||`, hence the brackets.
- In this step the code stands in the place of the chat (variant «В» of the paper). The chat beside it comes with its own piece.
- What a fallen Usta left in the files is looked after once at the start, in the background; no file is read before that is done (`Disk::begin`).
- Not here yet: a picture is told as «not text», «Open in…» opens the usual program at once instead of a menu, the way from Changes and from a drawing.

## Design

- `editor/`: `page.rs` the open files and the keyboard, `tabs.rs` the head, `path.rs` the line under it, `reason.rs` the one line that says why something is not as usual, `nothing.rs` the page without a file.
- A tab has no frame and no cross at rest: the one in front is bright with a hairline under it, an unsaved one has a white dot, and the pointer turns the dot into a cross. A look is in italics. What does not fit stands in a list with a number.
- There is no turquoise button on the page of code.
