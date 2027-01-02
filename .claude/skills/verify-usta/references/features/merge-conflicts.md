# Merge conflicts

Mine on the left, theirs on the right, the result below. Every place is answered by a button, a key or by hand.

## Sub-features

- `merge-open`: opens the files in conflict one after another. Its button reads `Go to the conflict` while the open file is not one of the merge, and `Next file` from a file that is settled.
- `merge-answer`: `Mine`, `Theirs`, `Both`, or written by hand.
- `merge-whole`: a deleted or a binary file is settled as a whole.
- `merge-give-up`: `Abort the merge` asks first, then every file goes back.
- `merge-ask`: asks Claude to settle it.
- `merge-names`: when the other side is the server, the sides are called `On this Mac` and `On GitHub`; two branches of this Mac stay `Mine` and `Theirs`.
- `merge-drops`: before a side is taken one quiet line says what it drops: how many lines and which, for the open place (`merge-drops`, `merge-place/mine`) and for `Take all`. A long line is told from where the two sides differ.
- `merge-late-save`: what is saved by ⌘S after a file was settled goes into the merge; marks of a conflict in it stop the end of the merge.

## How to get to it (user POV)

- The button at the foot of Changes leads to the first file when git has a conflict. The field for the message of the commit comes back once no file conflicts.
- `alt-1`, `alt-2`, `alt-3` at an open place, `f8` to the next one.

## Driving it with the driver

One picture: `scripts/play.sh feature merge-conflicts`.

Preconditions:

- Scene `parted`: the other side is the server. Scene `parted-here`: two branches of this Mac. Both lay a real git project into the temporary folder. The deeds of git are not done there; for those a git project with a merge that stopped, `--data`.

Steps:

- **Open.** Play `scripts/shots/parted.txt`. Both sides, the result and what each choice drops stand on one page.
- **Answer.** At an open place `key alt-1`. The count in `id:merge-bar` goes down, the next place comes.
- **Finish.** `click id:merge-finish`. The merge is made and the bar goes.

## Gotchas

- It is neither finished nor aborted while an agent works in the folder.
- A file that still holds conflict marks is never told as settled.
- The first place is shown again when the room of the text changes its height (the bar of the merge or a reason is drawn after it, the window grows or shrinks), as long as nobody scrolled, moved the cursor or changed the text: its buttons stay in sight also in a file that was open when the merge began.
