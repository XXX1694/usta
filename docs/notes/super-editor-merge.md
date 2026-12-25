## Changelog

- A merge conflict is settled in Usta: mine on the left, theirs on the right, the result below, and the result can be edited. Mine, Theirs and Both are buttons and keys, the count says which place it is.
- A merge can be given up at any moment: every file goes back to what it was. Work that nobody committed is never mixed into a merge.
- A file deleted on one side, or a file that is no text, is settled as a whole.
- The bar at the bottom shows the language server with its errors and the place of the cursor while the code is in front.
- Two files side by side are side by side again after a restart.
- ⌥⌘Z in the code puts back the change of git under the cursor.
- The way back (⌃-) returns to the very line a leap began at, even two lines away.

## Progress

- 2026-12-26. `ade_git::merge_here` leaves a merge open in the folder of the session, with the base in the marks (`diff3`). The editor reads mine, theirs and the base out of the marks and shows them as a dispute; the marks stay in the file until the last place is settled, so nobody commits a half by accident.
- What is settled is told to git with `git add` as the file is saved. How many files are settled is read from git (`--resolve-undo`), so it survives a restart.
- `editor::facts::facts` tells the bar below where the cursor stands and how the language server does. The bar listens to the page of code and to the field in front (`bar/reading.rs`); a press on a cell is F8 or ⌃G.

## Design

- Three parts need 640 points of width. In less the other side stands under my lines, as in a dispute with the agent.
- One bright deed: "Finish the merge", and only when nothing is left.
- The words of the editor are said in Kazakh too (`words/kk/code.toml` and the commands). They were written with the dictionary of `kazakh-words` and nobody has proofread them yet.
