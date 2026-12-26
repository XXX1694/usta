## Progress

- 2026-12-25. The editor loses no letter when Usta goes. Quitting waits (3 s at most) until every open text is in its draft or saved. A text that nothing keeps, that of a private file or one the disk would not take, is asked about: «Save · Don't save · Cancel» when nothing else is at stake, one sentence more in the usual question otherwise. The Mac hears of it before it logs out, an update waits for it («After you save»).
- A tab lets its document go only when the draft is on the disk. A draft that could not be written brings the tab back with the question. The same tab opened again meanwhile has its document with it, undo included.
- «Save» in the question of a closing tab waits for this very save (`Document::saves`). When it is refused the tab stays, says why and hears again; before, a later ⌘S closed it.
- A link that leads to a private file is private too.
