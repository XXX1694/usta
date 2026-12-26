# Merge conflicts

Mine on the left, theirs on the right, the result below. Every place is answered by a button, a key or by hand.

## Sub-features

- `merge-open`: opens the files in conflict one after another.
- `merge-answer`: `Mine`, `Theirs`, `Both`, or written by hand.
- `merge-whole`: a deleted or a binary file is settled as a whole.
- `merge-give-up`: gives the merge up, every file goes back.
- `merge-ask`: asks Claude to settle it.
- `merge-names`: when the other side is the server, the sides are called `On this Mac` and `On GitHub`; two branches of this Mac stay `Mine` and `Theirs`.

## How to get to it (user POV)

- The button at the foot of Changes leads to the first file when git has a conflict.
- `alt-1`, `alt-2`, `alt-3` at an open place, `f8` to the next one.

## Driving it with the driver

One picture: `scripts/feature.sh merge-conflicts`.

Preconditions:

- A git project with a merge that stopped, `--data`. No scene holds it.

Steps:

- **Answer.** At an open place `key alt-1`. The count in `id:merge-bar` goes down, the next place comes.
- **Finish.** `click id:merge-finish`. The merge is made and the bar goes.

## Gotchas

- It is neither finished nor given up while an agent works in the folder.
- A file that still holds conflict marks is never told as settled.
