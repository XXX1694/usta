## Changelog

- Keys and passwords from `.env` and files like it are hidden in the chat, the history and the data of Usta, also when a command prints them.

## Progress

- 2026-12-25. **A veil over the bus** (`ade-core/src/veil/{values,over}.rs`, `ade-bridge/src/engine/hushed.rs`). Every event passes it before anybody hears it, so the window, the store and the phone get the same hidden text.
  - Hidden are the values of the private files of the folder (`is_private`, now in `ade-core`), keys that show by their beginning (`ghp_`, `sk-`, …), keys of a server between BEGIN and END, and a name with a password in an address.
  - What a tool reads from a private file or writes into it is not told at all, only that it did and how many lines changed.
  - The values are read into memory when Usta meets the folder, again with every message, and before the event of a tool that names a private file is told. They are written nowhere, a print of them shows only their number.
  - Ordinary values stay readable: under eight letters, addresses of this Mac, folders, names of environments, words without a digit whose name does not say it is a secret.
  - The answers of the person go to the agent as they are.

## Known issues

- A value that is short, encoded or cut into pieces is not recognised.
- A value of a private file with letters and digits is hidden everywhere, also when it is no secret, such as the name of a region.
- Not in this piece: a card before the agent commits `.env`, a private file that is taken into a commit from the window only when it is marked, and a worktree with a loose `.env` that is not used again.
- What was written before this version stays as it is.
