# A project in trouble

A folder that moved, a disk that is away, no rights, broken settings, a folder of a stranger: the project says what stands in its way, with the button that repairs it.

## Sub-features

- `ground-moved`: a moved folder is found again with its sessions and worktrees.
- `ground-read-only`: a folder that may not be written.
- `ground-settings`: a mistake in the settings of Claude, with its line.
- `ground-back`: the repair is noticed by itself.
- `ground-hooks`: puts the lines through which Claude Code tells Usta what it does into the project, and repairs them.
- `ground-stranger`: asks before git runs a command that a folder brings along.
- `ground-forget`: lists the trusted folders and forgets one.

## How to get to it (user POV)

- The sign stands on the page of the project, on Home, in `New session` and in the chat.
- `Settings` > `Projects` > `Trusted folders`.

## Driving it with the driver

No picture: the folder has to be moved or broken after it was added, which a script of one picture cannot do.

Preconditions:

- `--data` and a throwaway folder that is moved, locked or broken by hand. No scene holds it.

Steps:

- **Closest path.** `cargo test -p ade-ui --features driver --test all ground::`, `moved::` and `strange_folder::` drive the same window.

## Gotchas

- Until the answer about a strange folder nothing of git runs, so Changes and Commits stay shut.
