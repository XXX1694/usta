## Changelog

- Every worktree can have a database of its own: a Postgres or MySQL of your compose file, or a SQLite file of the project. Turn it on in the project, tab Worktrees. Two sessions of one project no longer spoil each other's data.
- What Usta does not know about a database, it says: an address on another computer, a port no service of the project has, an address put together from other variables.

## Progress

- **A base for every worktree** (`ade-services/src/base/`). Found without guessing: a variable of `.env*` in the root of the project that holds an address on this computer, whose port a service of its own compose file publishes; and files git ignores that begin with the head of SQLite. Everything else is `Unsure` and is named. Separate variables (`DB_HOST`, `DB_NAME`) are named and not copied; `.env` of subfolders is not read yet.
- The person turns it on for the project (`Approvals::approve_bases`, beside the approved commands, outside of the project). When the addresses change later, nothing new is made before they say so again.
- A worktree `slot-3` gets `harbor_dev_copy_3` through the same variables, with the data of the common base at that moment (`pg_dump`, `mysqldump` inside the container; the backup of SQLite, so a base in use is copied whole). The same work keeps its data: the session that holds the worktree, on whatever branch it stands, the task that goes on in it, and a new session on the same branch. Other work begins anew, a removed worktree takes its base along; if the server sleeps then, the next tidying does it.
- **A worktree never falls back to the common base.** Its variables always name its own base, also when that one could not be made: the program fails with "does not exist" instead of writing into the common one. A variable whose address can no longer be read (put together, two answers, gone) leads to `no-database-of-its-own.invalid`, a name no network resolves. The window says why, the morning says it for a task of the queue.
- The checks on Stop and the check after a restart get the same variables (`ade_services::env_of_a_copy`). When they cannot be read, the checks do not run and say so.
- When the list of approved bases cannot be read, nothing is dropped: a worktree keeps what it had, a new one gets addresses that lead nowhere.
- Turning it off asks first and names the bases that go. They go when their sessions open again, because an agent may be at work in one now. A base taken off the list alone goes with its worktree.
- A base over 500 MB is not copied (`pg_database_size`, `information_schema`). The making of one is written down before it begins, so what a stopped copy left behind is Usta's to make anew or to drop; inside the container `timeout` ends it before Usta stops waiting.
- Usta drops only what `slot-N.base.json` says it made. A base of the same name that somebody else made is left alone and named. The record holds no address and no password.
- The variables reach the agent, the setup and Run. A program that reads `.env` over the environment (`override: true`, `source .env`) goes to the common base; that cannot be seen from outside.
- `ade_git::bases_are_given`: a given SQLite file does not keep its worktree from being removed, however it changed.
- Checked with real servers on a branch `live/…`: `crates/ade-services/tests/live/bases.rs`.
- The door is `closed::Part::OwnBase`.

## Design

- A section Database under the worktrees of a project: one switch, then a row for every base (the name in mono, what it is in quiet ink), then a quiet sentence for what is not known. A project without any of this has no section.
