# Before and after

When an agent has played a saved scenario, the end of its turn says how many screens look different, and a curtain shows the two pictures.

## Sub-features

- `looks-told`: a line under the turn with the number of changed screens.
- `looks-curtain`: a curtain between the two pictures, places framed.
- `looks-right`: `As it should be` makes the new look the one to compare with, `All N as they should be` does it for every changed screen.
- `looks-fix`: `Fix it` puts both pictures into the message.

## How to get to it (user POV)

- The line comes by itself at the end of a turn that played a saved scenario.

## Driving it with the driver

One picture: `scripts/play.sh feature before-and-after`.

Preconditions:

- Scene `looks`.

Steps:

- **Open.** Play `scripts/shots/looks-open.txt`. The pair stands in the body of its device with a curtain.
- **Large.** Play `scripts/shots/looks-large.txt`. `key left` and `key right` move the curtain.
- **Fix.** Play `scripts/shots/looks-fix.txt`. Two tiles stand in the message box and nothing is sent.

## Gotchas

- Without a saved scenario there is nothing to compare, and no line comes.
- Screens taken in other conditions are no pair, the words say so.
