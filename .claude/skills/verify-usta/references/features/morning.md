# The morning after

Home tells what the queue did: a ladder of bars on one scale from the evening to now, what is checked, what is not and why something stopped.

## Sub-features

- `morning-ladder`: every task is a bar on one scale, failures first.
- `morning-result`: a click unfolds the price, the time and the change.
- `morning-found`: an agent that changed nothing tells what it found.
- `morning-secret`: a commit that holds a private file says so in its row.
- `morning-again`: puts a task into the queue once more.
- `morning-summary`: copies the result as a short text by project: what is done and checked, what failed, what waits for an answer, with the links of the pull requests. Keys and home folders are taken out. It works also after everything was marked as seen.
- `morning-window-killed`: the night is whole also when the window was killed.

## How to get to it (user POV)

- Open Usta after the queue has worked. The ladder stands on Home above the lanes, as wide as they are together.
- The dots at the right of its heading: `Mark all as seen`, `Copy summary`. `Copy the morning summary` in the palette does the same at any time.

## Driving it with the driver

One picture: `scripts/play.sh feature morning`.

Preconditions:

- Scene `morning`.

Steps:

- **Unfold.** Play `scripts/shots/morning-open.txt`. The row of the task opens in place with its facts.
- **Go on.** Open the session from the row and write. The agent comes back by itself.
- **Copy.** `click id:home-away-more`, `Copy summary`, or `key cmd-k`, `type morning summary`, `key enter`. A notice says `Summary copied`.

## Gotchas

- `Not checked` is an honest end and no failure: the task had no check, or a file changed after it.
- The summary holds what ended overnight, or, after a shorter absence and without one, what ended in the last 24 hours. The heading goes with its last row, then only the palette copies.
- A row that was seen leaves. Take a fresh scene for a second proof.
