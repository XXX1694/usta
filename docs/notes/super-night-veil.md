## Changelog

- Keys and passwords from `.env` and files like it are hidden in the chat, the history and the data of Usta, also when a command prints them.

## Progress

- 2026-12-25. **A veil over the bus** (`ade-core/src/veil/{values,over}.rs`, `ade-bridge/src/engine/hushed.rs`). Every event passes it before anybody hears it, so the window, the store and the phone get the same hidden text.
  - Hidden are the values of the private files of the folder (`is_private`, now in `ade-core`), keys that show by their beginning (`ghp_`, `sk-`, …), keys of a server between BEGIN and END, and a name with a password in an address.
  - What a tool reads from a private file or writes into it is not told at all, only that it did and how many lines changed.
  - The values are read into memory when Usta meets the folder, again with every message, and before the event of a tool that names a private file is told. They are written nowhere, a print of them shows only their number.
  - A key of a server hides itself and nothing beside it is missed: its lines are read between BEGIN and END, the rest of the file name by name, and a JSON file field by field (`veil/written.rs`). Certificates are for everybody and are not learned.
  - The private files of the whole repository are read, those of the project a worktree was made from, and those in a folder git ignores whole, unless it is a folder of builds (`ade-git/src/private/within.rs`, up to 1,000 names and four folders deep).
  - A command that names a private file elsewhere teaches Usta its values by the path: relative to the folder of the call, after `cd` and `-C`, in the home folder, by a pattern (`engine/hushed/named.rs`). What a command writes into such a file is learned from the command itself, before it runs.
  - A private file Usta cannot read itself (over `ssh`, in a container, `git show HEAD:.env`, `find … -exec`, a variable in the path) hides all that was printed. Commands that only name files (`ls`, `rm`, `git add`, …) keep their words.
  - Ordinary values stay readable: under eight letters, addresses of this Mac, folders, names of environments, words without a digit whose name does not say it is a secret.
  - The answers of the person go to the agent as they are.

- 2026-12-25. **The files do not go back under an agent** (`engine/keeper/way_back.rs`). A return that waited for a snapshot looks again whether the agent stands; a message that has waited five seconds calls a return off that has not begun and waits for one that has.

## Known issues

- A value that is short, encoded or cut into pieces is not recognised.
- A value of a private file with letters and digits is hidden everywhere, also when it is no secret, such as the name of a region.
- Not in this piece: a card before the agent commits `.env`, a private file that is taken into a commit from the window only when it is marked, and a worktree with a loose `.env` that is not used again.
- What was written before this version stays as it is.
- A file with secrets whose name does not say so is not known, wherever it lies.
- What a command in the background prints later is hidden only when Usta could read the file itself.
