# Two sessions side by side

A second chat stands beside the first. One of them is active, and only it hears the keyboard.

## Sub-features

- `two-open`: opens by a key, the menu, an Option click or by carrying a row to the right half.
- `two-active`: only the active column gets Enter, Stop and files.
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

- **Open.** `key cmd-\`. `id:chat-front` and `id:chat-beside` stand side by side.
- **Go over.** `key cmd-alt-right`, `type hello`. The words stand in the right box only.
- **Close.** `key cmd-shift-\`. One chat has the middle again.

## Gotchas

- In a narrow window the sidebar and the panel give way first, two chats last.
- While the code is in front the same keys split the code.
