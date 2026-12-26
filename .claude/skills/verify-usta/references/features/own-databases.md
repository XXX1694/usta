# A database for every worktree

Two sessions of one project no longer spoil each other's data: every worktree gets a copy of the Postgres, MySQL or SQLite of the project.

Behind the door `OwnBase`: a release does not show it yet.

## Sub-features

- `base-found` finds the databases and names what it does not know.
- `base-on` one switch for the project.
- `base-own` every worktree reads and writes its own.
- `base-never-common` never falls back to the common one in silence.
- `base-off` turning it off asks and names what goes.

## How to get to it (user POV)

- The page of a project, tab `Worktrees`, section `Database`.

## Driving it with the driver

Preconditions:

- The door `OwnBase` is shut in a release. A debug build has it open.
- Docker with a service of the compose file, or a SQLite file that git ignores.

Steps:

- **Switch.** `click id:bases-switch`. Rows name each database, `Take these` confirms.

## Gotchas

- A program that reads `.env` over its environment goes to the common base, and nobody can see that from outside.
- A base over 500 MB is not copied.
- Real servers are tried by `crates/ade-services/tests/live/bases.rs`, not by the window.
