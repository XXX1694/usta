# The morning after

Home tells what the queue did: a ladder of bars on one scale from the evening to now, what is checked, what is not and why something stopped.

## Sub-features

- `morning-ladder`: every task is a bar on one scale, failures first.
- `morning-result`: a click unfolds the price, the time and the change.
- `morning-found`: an agent that changed nothing tells what it found.
- `morning-secret`: a commit that holds a private file says so in its row.
- `morning-again`: puts a task into the queue once more.
- `morning-window-killed`: the night is whole also when the window was killed.

## How to get to it (user POV)

- Open Usta after the queue has worked. The ladder stands on Home above the lanes, as wide as they are together.

## Driving it with the driver

One picture: `scripts/feature.sh morning`.

Preconditions:

- Scene `morning`.

Steps:

- **Unfold.** Play `scripts/shots/morning-open.txt`. The row of the task opens in place with its facts.
- **Go on.** Open the session from the row and write. The agent comes back by itself.

## Gotchas

- `Not checked` is an honest end and no failure: the task had no check, or a file changed after it.
- A row that was seen leaves. Take a fresh scene for a second proof.
