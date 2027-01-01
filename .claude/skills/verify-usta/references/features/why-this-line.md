# Why this line

A click on a line of Changes tells the message it came from, what the agent said before the edit and what was checked after it.

## Sub-features

- `why-line`: message, words and checks, each leads into the chat.
- `why-honest`: says when a command, another session or the person wrote it.
- `why-messages`: the changes stand by messages instead of files.

## How to get to it (user POV)

- Click a line in Changes. `Messages` beside `Files` over the list turns the order.

## Driving it with the driver

One picture: `scripts/play.sh feature why-this-line`.

Preconditions:

- Scene `why`.

Steps:

- **Line.** Open the scene, `click` a changed line. `id:why` holds `id:why-asked`, `id:why-said` and `id:why-checked`.
- **By messages.** Press `Messages` in `id:why-switch`. Each message stands with the lines it brought.

## Gotchas

- The same click offers a comment. Type to comment, look to read.
