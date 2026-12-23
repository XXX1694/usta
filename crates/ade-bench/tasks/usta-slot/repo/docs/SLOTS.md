# Slots

A slot is a worktree of the project that sessions use one after another. A session takes one (`Pool::acquire`) and gives it back (`Pool::release`). A free slot is used again: it is brought up to date with the remote and starts clean on the branch of the next session.

The folder of a slot is an ordinary folder. A person can have it open in an editor at any time, whether the slot is free or taken.

- Whatever is in a slot and not committed when it is made clean for the next session is written down first, as a patch in `usta/reverted` of the slot's git folder: changed files, new files, staged or not.
- It does not matter when it was typed: before the slot was asked for, or while it is being prepared.
- The next session starts clean.
