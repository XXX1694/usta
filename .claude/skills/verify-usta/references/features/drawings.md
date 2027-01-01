# Drawings in the chat

Claude draws a diagram, a chart or an illustration, and Usta shows it in its own look without a browser.

## Sub-features

- `draw-tool`: diagrams and charts from the tool of Usta.
- `draw-mermaid`: Mermaid and SVG blocks of the text.
- `draw-large`: opens large, names a part under the pointer.
- `draw-change`: a drawing of the same name is changed in its place.
- `draw-refused`: a picture that cannot be rendered says so in its place, with the reason under `Details`.
- `draw-seen`: a picture whose ink is as dark as the page is drawn in the ink of the page.

## How to get to it (user POV)

- Ask Claude how something is built, for a chart of some numbers, or for an infographic or a picture, in English, Russian or Kazakh.

## Driving it with the driver

One picture: `scripts/play.sh feature drawings`.

Preconditions:

- Scene `drawings`.

Steps:

- **Large.** `click` a drawing. `id:large-drawing` opens, `key escape` closes it.
- **Refused.** Needs a store with a picture the renderer cannot read, no scene has one. `id:not-drawn-details` shows the reason and hides it again.

## Gotchas

- A drawing out of sight is not laid out. Scroll to it before a picture is taken.
- What cannot be read stands as code with one line that says so.
- A picture the renderer refuses never reaches the chat from the tool: the agent hears the reason and draws again. The line in the chat is for a picture an older Usta kept, and for what slips past.
- The reason under `Details` is the renderer's own and stays English. Such a plate opens nothing large and has no menu: not by a click, not by Enter or Space on it in the feed.
- The tool tries a picture in the renderer of the window before it answers, for four seconds at most. One that takes longer, paints nothing, or is nearly all the colour of the page is refused to the agent with that reason and never reaches the chat.
- A picture has limits, each said to the agent by name: 4,000 shapes once every `use`, marker, mask and pattern is counted, 16 levels, 2,000 letters in a text and 20,000 in all, masks, clip paths and patterns one level deep, masks and clip paths 120 times, gradients and patterns on 240 shapes, a pattern in the units of the picture (`patternUnits="userSpaceOnUse"`, the refusal ends with an example to copy) with a tile no larger than the picture and, for a picture drawn now, no smaller than half a unit, which is a pixel of the chat, eight see-through groups in one another and a thousand in all, 200,000 dashes, a `<style>` of 16 KB. A kept picture beyond them stands as the refused line.
- `draw-seen` changes only the ink the `<svg>` itself names, and only in two cases: the picture as written is hardly seen at all, or what takes that ink is black on the page and the ink of the page hides nothing that is seen as written. An edge counts as hidden when its step of brightness falls by more than half, whatever the hue: black words on a yellow, lime or teal chip stay black, a black mark under an orange dot is lit. `fill="none"`, a light ink and an ink one sees through wholly, however it is spelled (`transparent`, `rgba(0,0,0,0)`, `#0000`), are never changed; an ink one sees through in part keeps that. Every change is told to the agent. A picture that stays as written although parts of it are black on the black page stands in the chat as written, and the agent hears one sentence, `Part of it cannot be seen`, so that it can draw it again. A picture dark by the inks of its own shapes gets no such sentence.
- The first time a kept picture is refused after a start, its plate has the height of the picture for a moment and then shrinks to the line. From then on it starts as the line.
- A picture that arrives while a slow one is still being drawn waits as an empty plate, not as the refused line, and is drawn when the slow one has ended.
- The more see-through shapes, gradients and patterns a picture has, the fewer pixels it is painted on: the chat, the large view and `Copy` share that bound. Opened large, such a picture is soft when zoomed in. A size that takes longer than four seconds is left for the size that was drawn in time. The heaviest picture found inside the limits (see-through groups, each masked and clipped and larger than the picture) takes Usta to about 1.1 GB for two seconds when it is opened large.
