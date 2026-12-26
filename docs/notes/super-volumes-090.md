## Changelog

### Fixed

- "Find when it broke" clears after itself in Docker only what the search made. A volume with a name of its own in the compose file is the one your project uses, and it is never removed; the offer names it before the search, next to the database.
- ⌘K offers a new file only for a name with a dot or a slash. A word that is nowhere finds nothing, and Enter makes no empty file of it.
- (0.10.0) A variant you stopped in its chat and then wrote to answers you: its agent is no longer ended in the middle of the answer, and stays for a minute after it.
- (0.10.0) A task that goes on in the worktree of the task before it no longer works beside an agent you opened there yourself. While you go on in that chat, the task says that it waits for you.

## Progress

- `broke/ground/clears.sh` takes away what carries the label `com.docker.compose.project=<name of the copy>`: containers with their nameless volumes, then networks and images by `down` without `--volumes`, then the volumes with the label. No name comes from the compose file.
- `Docker::volumes_met_in` asks `docker compose -p usta-apart config`: a volume whose name does not carry that project is shared with the project of the person, `external` ones too. They are told with the words and in the place of a base of `.env`. Without Docker or with a file that cannot be read nothing is said, and the check cannot bring such a volume up either.
- The line it replaces, `docker compose -p <copy> down --volumes`, spared a named volume too: with `-p` and no `-f` Compose does not read the file and takes the volumes by the same label (sources of 2.24, 2.40, 5.0.2, 5.1.0; seen live with 5.1.3). With `-f` the volume goes. Usta no longer leans on that.
- What stays true: a check that itself starts Compose brings earlier versions of the code to the named volume of the person (seen live). Hence the words before the search.
- Nobody else in Usta removes a volume: worktrees, own databases and the stand of the pictures never call `down`, `volume rm` or `prune`. An own database goes by `dropdb` of the name Usta gave it. A test reads the sources for it.
- The live test `broke_live` stands behind `#[ignore]` and runs on a branch `live/<name>`.
- (0.10.0) `lets_go_of_who_ended`: nobody is let go while they answer the person, and what was written to after its end has the same minute as every other end. "Stop" of the queue still ends an agent at once, its session is over by then.
- (0.10.0) `ends_every_agent_of` ends the agent of the queue and those the window opened for the same session; the variants and `prepares` use the one function.
- (0.10.0) A copy held by the person is `QueueReason::FolderBusy`, one held by a task is `AfterTask`. No new reason on the wire: an older window says "when the project folder is free".
