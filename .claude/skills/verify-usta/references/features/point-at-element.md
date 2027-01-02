# Point at an element

The person points at an element of a live screen, and it stands in the message as a small picture with its name.

## Sub-features

- `point-click`: frames what the pointer is over, a click gives it.
- `point-keys`: the arrows walk the elements.
- `point-private`: what stands in a password field never goes along. The chip says so whole beside the smallest phone; its name is cut first.

## How to get to it (user POV)

- `cmd-shift-s`, `Point` in Preview, `View` > `Point at an element`.

## Driving it with the driver

One picture: `scripts/play.sh feature point-at-element`.

Preconditions:

- Scene `preview`.

Steps:

- **Walk.** Play `scripts/shots/point-hover.txt`. A frame and a name stand on the element.
- **Give.** Play `scripts/shots/point-chip.txt`. The tile stands over the word `larger`.
- **Private.** Play `scripts/shots/point-private.txt`. The field says that its text is covered.

## Gotchas

- A screen that never stands still gives nothing and says so.
- While pointing a click never touches the app.
