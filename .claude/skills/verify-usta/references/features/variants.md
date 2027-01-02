# Several ways on one task

One task is done by two to four agents, each in a copy of its own, and stands compared side by side. The person takes one, Usta never names a winner.

## Sub-features

- `variants-start`: `Try it several ways…` with a model, an effort and other words for each.
- `variants-forecast`: says before the start what it takes of the plan.
- `variants-compare`: columns with the picture, the last words, checks, size, time and the cost at API prices (a hint on the name of the row says that a plan is not billed by it).
- `variants-take`: `Take this` lets one go on and the others rest, also when that one was stopped.
- `variants-kept`: keeps the others for seven days and brings one back whole.
- `variants-one-line`: a group is one line on Home and in the list of projects.

## How to get to it (user POV)

- `cmd-n`, the line of choices, `Try it several ways…`.
- `Compare` in the line of the group, `Compare variants` in the palette.

## Driving it with the driver

One picture: `scripts/play.sh feature variants`.

Preconditions:

- Scenes `variants`, `variants-home`, `variants-chosen`.

Steps:

- **Compare.** Open scene `variants`. `key right` goes from column to column, `key enter` opens the chat of one. `id:variants-pair` (`Compare code`) shows the code of two beside each other; `Variants` leads back to the table. When the two cannot be compared the page says which: the folder of which variant is gone, which variant has no worktree, or that the difference could not be read. Scrolled down, `id:variants-names` keeps the number and the model of every column on top. `Take this` of a variant that still works rests and says `Still working` under the pointer.
- **Form.** In scene `home`, `click id:strip-new-session`, `click id:new-session-choices`, `click id:try-several`. A list of variants takes the place of the agent.
- **After the choice.** Open scene `variants-chosen`. The strip `id:variants-strip` says until when the others stay.

## Gotchas

- No key alone ever takes a variant. A press on `Take this` is needed.
- The start is refused with uncommitted files, too few free worktrees or too little space; the form says which.
