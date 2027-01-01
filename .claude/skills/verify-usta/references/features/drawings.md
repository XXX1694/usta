# Drawings in the chat

Claude draws a diagram, a chart or an illustration, and Usta shows it in its own look without a browser.

## Sub-features

- `draw-tool`: diagrams and charts from the tool of Usta.
- `draw-mermaid`: Mermaid and SVG blocks of the text.
- `draw-large`: opens large, names a part under the pointer.
- `draw-change`: a drawing of the same name is changed in its place.

## How to get to it (user POV)

- Ask Claude how something is built, for a chart of some numbers, or for an infographic or a picture, in English, Russian or Kazakh.

## Driving it with the driver

One picture: `scripts/play.sh feature drawings`.

Preconditions:

- Scene `drawings`.

Steps:

- **Large.** `click` a drawing. `id:large-drawing` opens, `key escape` closes it.

## Gotchas

- A drawing out of sight is not laid out. Scroll to it before a picture is taken.
- What cannot be read stands as code with one line that says so.
