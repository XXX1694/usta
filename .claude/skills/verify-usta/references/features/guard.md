# What an agent may not do in silence

A guard looks at every command before it runs, in every mode, also in Auto. What cannot be undone, what touches a server and what was written by strangers comes to the person as a card.

## Sub-features

- `guard-final`: asks before a forced push, a merge, a release, a deleted repository or Docker data.
- `guard-server`: asks before anything but plain reading on a server, a cluster, a deploy or a migration.
- `guard-downloaded`: asks before what was just downloaded is run.
- `guard-strangers`: after reading text by other people a session asks before everything but reading. A tool of an MCP server counts as reading only when its name holds a looking word (`get`, `list`, `search`, `read`…) and none of 73 verbs of change (`delete`, `send`, `update`, and since 0.15.0 also `mark`, `drop`, `rename`, `put`, `clear`, `reset`, `cancel`, `restore`, `subscribe` and their kin): `mark_all_notifications_read` is asked about. A word that is a noun in the names of reads (`pull`, `push`, `block`, `schedule`, `order`…) asks nothing: `get_pull_request` stays unasked. Of Usta’s own MCP server only a tool of its catalogue under its whole name (`mcp__usta__device_tap`) passes unasked; a server whose name begins like it (`usta__x`, `usta_`) is judged like every server of others, and so is a tool nobody of Usta knows.
- `guard-secret-commit`: asks before a private file goes into a commit, and names it.
- `guard-secret-hidden`: values of private files are hidden in the chat, the history and the data of Usta.
- `guard-lead`: the lead of a team may not write code itself.
- `guard-windows`: no agent opens the window of a simulator or an emulator.
- `guard-phone`: an agent only reads a phone from the shell, and while one is plugged in a bare `flutter run`, `gradlew installDebug` or `adb` has to name its device. Erasing or resetting a phone is refused. This holds with `guard-off` too.
- `guard-stays`: outlives a cleanup of the project, and a time without it is told.
- `guard-frozen`: a frozen Usta refuses calls instead of letting them pass.
- `guard-off`: one switch turns the asking off.

## How to get to it (user POV)

- It comes by itself as a card. The switch is `Settings` > `Claude Code` > `Ask before what cannot be undone`.

## Driving it with the driver

One picture: `scripts/play.sh feature guard`.

Preconditions:

- Scenes `guard`, `guard-server`, `guard-text`.

Steps:

- **Merge.** Open `guard`. The card says that it is asked in Auto too, and `Allow always` is not there.
- **Server.** Open `guard-server`. The card names the server and the deed.
- **Text of strangers.** Open `guard-text`. The card names who wrote it and offers `Stop asking here…`.

## Gotchas

- The guard reads commands, it is no wall: a script with the same command inside gets around it. Settings say so.
- Hooks hold only for agents Usta starts. Claude Code in another terminal is not guarded.
