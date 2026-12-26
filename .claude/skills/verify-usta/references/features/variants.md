# Several ways on one task

One task is done by two to four agents, each in a copy of its own, and stands compared side by side. The person takes one, Usta never names a winner.

Behind the door `Variants`: a release does not show it yet.

## Sub-features

- `variants-start` `Try it several ways…` with a model, an effort and other words for each.
- `variants-forecast` says before the start what it takes of the plan.
- `variants-compare` columns with the picture, the last words, checks, size, time and cost.
- `variants-take` `Take this` lets one go on and the others rest.
- `variants-kept` keeps the others for seven days and brings one back whole.
- `variants-one-line` a group is one line on Home and in the sidebar.

## How to get to it (user POV)

- `cmd-n`, the line of choices, `Try it several ways…`.
- `Compare` in the line of the group, `Compare variants` in the palette.

## Driving it with the driver

Preconditions:

- The door `Variants` is shut in a release. A debug build has it open.
- Scenes `variants`, `variants-home`, `variants-chosen`.

Steps:

- **Compare.** Open scene `variants`. `key right` goes from column to column, `key enter` opens the chat of one.
- **Form.** In scene `home`, `click id:sidebar-new-session`, `click id:new-session-choices`, `click id:try-several`. A list of variants takes the place of the agent.
- **After the choice.** Open scene `variants-chosen`. The strip `id:variants-strip` says until when the others stay.

## Gotchas

- No key alone ever takes a variant. A press on `Take this` is needed.
- The start is refused with uncommitted files, too few free worktrees or too little space; the form says which.
