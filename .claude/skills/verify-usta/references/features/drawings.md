# Drawings in the chat

Claude draws a diagram, a chart or an illustration, and Usta shows it in its own look without a browser.

## Sub-features

- `draw-tool`: diagrams and charts from the tool of Usta.
- `draw-mermaid`: Mermaid and SVG blocks of the text.
- `draw-large`: opens large, names a part under the pointer.
- `draw-change`: a drawing of the same name is changed in its place.
- `draw-refused`: a picture that cannot be rendered says so in its place, with the reason under `Details`.

## How to get to it (user POV)

- Ask Claude how something is built, for a chart of some numbers, or for an infographic or a picture, in English, Russian or Kazakh.

## Driving it with the driver

One picture: `scripts/feature.sh drawings`.

Preconditions:

- Scene `drawings`.

Steps:

- **Large.** `click` a drawing. `id:large-drawing` opens, `key escape` closes it.
- **Refused.** Needs a store with a picture the renderer cannot read, no scene has one. `id:not-drawn-details` shows the reason and hides it again.

## Gotchas

- A drawing out of sight is not laid out. Scroll to it before a picture is taken.
- What cannot be read stands as code with one line that says so.
- A picture the renderer refuses never reaches the chat from the tool: the agent hears the reason and draws again. The line in the chat is for a picture an older Usta kept, and for what slips past.
- The reason under `Details` is the renderer's own and stays English. Such a plate opens nothing large and has no menu.
