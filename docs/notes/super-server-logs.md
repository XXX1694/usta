## Progress

- 2026-12-25. **Logs of servers** (`ade-services/src/{pipe,groups}.rs`, `ade-ui/src/sources.rs`, `panel/services/{far,errors,add}.rs`). A source is a name and a command a person wrote in the settings of the project or under Services; it is kept beside the window (`log-sources/<project>.toml`, only for the owner), not in the repository and not in the database. It starts only by a press.
- The command runs in a tab of the terminal, so a password is asked there. What it prints also goes through a named pipe to Usta: whole lines, whatever the width of the tab, nothing on the disk. Whoever stops listening ends the command, so a closed window keeps no connection.
- Errors stand in groups: the first line without its time, numbers, addresses, quoted words and keys; the count, the last time and one example. "Give to Claude" gives the example and the count.

## Design

- **A log of a server**: a row under "On servers" with the command as its quiet word while it runs. "Errors" is open first. A group is `×14`, the line in mono, the time at the end; one example opens under it on the inset ground.
