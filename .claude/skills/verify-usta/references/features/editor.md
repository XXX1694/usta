# Editor

Files open in tabs beside the chat. The editor saves without spoiling the form of a file, keeps unsaved text over a crash and marks what changed since the last commit.

## Sub-features

- `editor-open`: tabs that stand there after a restart.
- `editor-save`: saves and keeps line ends, marks and rights.
- `editor-unsaved`: unsaved text comes back after a restart or a crash.
- `editor-past`: `Past versions of the file` brings an earlier text back; it is also in the menu of a file in the tree and of a tab.
- `editor-two`: a second area beside the first.
- `editor-find`: finds and replaces in the file.
- `editor-lines`: moves, doubles, removes and comments lines, chooses the same words.
- `editor-folds`: folds blocks.
- `editor-git-marks`: marks changed lines, a click shows what was there and puts it back.
- `editor-steps`: back and ahead through the places.
- `editor-outside`: opens the file in another program at the same line.
- `editor-private`: the unsaved text of a private file is never kept aside.

## How to get to it (user POV)

- `cmd-e` goes to the code and back; the `Chat` button at the end of the file tabs (`id:code-to-chat`) stands only where the panel offers no `Chat` tab. A click on a file in the tree, on a path in the chat, or `Edit here` in Changes.
- The keys stand in `docs/KEYS.md` under `In the code`.

## Driving it with the driver

One picture: `scripts/play.sh feature editor`.

Preconditions:

- A real folder with `--data`; the picture makes one with `scripts/shots/ground/shop.sh`.

Steps:

- **Open.** `key cmd-e`, `click id:code-open-file`, `type read`, `key enter`. The tab stands in `id:code-tabs`.
- **Save.** `type x`, `key cmd-s`. The sign of the unsaved tab goes and the file on the disk holds the letter.
- **Two areas.** `key cmd-\`. The second area opens with the same file.

## Gotchas

- `View` > `Code`, `cmd-e`, the tree and the palette are the ways in.
- Only UTF-8 is written. Another encoding, a large file and a locked file open to be read, with the reason over the text.
