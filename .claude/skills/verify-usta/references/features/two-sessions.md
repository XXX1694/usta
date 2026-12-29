# Two sessions side by side

A second chat stands beside the first. One of them is active, and only it hears the keyboard.

## Sub-features

- `two-open`: opens by a key, the menu, an Option click or by carrying a row to the right half.
- `two-active`: only the active column gets Enter, Stop and files. The island of the message box lies under the active chat only, and an open question of that chat stands on it; a question of the chat behind stays a card in its feed.
- `two-sheet`: the two chats are one dense sheet with a seam: each is round and lined at its outer side, square and without a hairline where they meet.
- `two-close`: closing a column leaves its agent at work.
- `two-restart`: both are there again after a restart.

## How to get to it (user POV)

- `cmd-\` opens the last session beside, `cmd-shift-\` closes a column, `cmd-alt-left` and `cmd-alt-right` go between them.
- `Open beside` in the menu of a session, or an Option click on its row.

## Driving it with the driver

One picture: `scripts/feature.sh two-sessions`.

Preconditions:

- Scene `chat` at 1440x900.

Steps:

- **Open.** `key cmd-\`. `id:chat-front` and `id:chat-beside` stand side by side, with nothing between them; `id:island-composer` is as wide as the front one.
- **Go over.** `key cmd-alt-right`, `type hello`. The words stand in the right box only.
- **Close.** `key cmd-shift-\`. One chat has the middle again.

## Gotchas

- In a narrow window the sidebar and the panel give way first, two chats last.
- While the code is in front the same keys split the code.
