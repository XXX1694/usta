# The morning after

Home tells what the queue did: a ladder of bars on one scale from the evening to now, what is checked, what is not and why something stopped.

## Sub-features

- `morning-ladder`: every task is a bar on one scale, failures first. The pointer over the scale shows its moment: a line through every row and the time over it. A secret that went into a commit is told by its file, and that line is never cut at its end; why a task stopped is told without its details until the row is opened.
- `morning-result`: a click unfolds the price, the time and the change.
- `morning-found`: an agent that changed nothing tells what it found.
- `morning-secret`: a commit that holds a private file says so in its row.
- `morning-again`: puts a task into the queue once more.
- `morning-summary`: copies the result as a short text by project: what is done and checked, what failed, what waits for an answer, with the links of the pull requests. Keys and home folders are taken out. It works also after everything was marked as seen.
- `morning-picture`: copies the night as a picture to publish: how many tasks are done and of how many, how many passed their checks, how long the agents worked, the mark of Usta and the address of the download. No project, task, branch, path or person is on it, and Usta sends it nowhere.
- `morning-window-killed`: the night is whole also when the window was killed.

## How to get to it (user POV)

- Open Usta after the queue has worked. The ladder stands on Home above the lanes, as wide as they are together.
- The dots at the right of its heading: `Mark all as seen`, `Copy summary`, `Copy picture`. `Copy the morning summary` and `Copy the night as a picture` in the palette do the same at any time.

## Driving it with the driver

One picture: `scripts/play.sh feature morning`.

Preconditions:

- Scene `morning`.

Steps:

- **Unfold.** Play `scripts/shots/morning-open.txt`. The row of the task opens in place with its facts.
- **Go on.** Open the session from the row and write. The agent comes back by itself.
- **Copy.** `click id:home-away-more`, `Copy summary`, or `key cmd-k`, `type morning summary`, `key enter`. A notice says `Summary copied`.
- **Picture.** `click id:home-away-more`: `Copy picture` stands under `Copy summary`. Or `key cmd-k`, `type night picture`, `key enter`. A notice says `Picture copied`.

## Gotchas

- `Not checked` is an honest end and no failure: the task had no check, or a file changed after it.
- The summary holds what ended overnight, or, after a shorter absence and without one, what ended in the last 24 hours. The heading goes with its last row, then only the palette copies.
- A row that was seen leaves. Take a fresh scene for a second proof.
- The picture counts the tasks the summary tells, so the two always agree. It is offered only when the queue finished at least one task; a night in which everything failed has a summary and no picture.
- The picture is always the black page, 1280 × 720 dots (640 × 360 at twice the size), whatever look the window wears, with its words in the language of the window. A time nobody measured is left out.
- A driven run keeps a clipboard of its own, so a driver picture shows the action and the notice, not the picture: that is held by `home::tests::picture`.
