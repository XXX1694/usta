## Changelog

- Before an update changes your session history, Usta keeps a copy of it, the three last ones. When you go back to an older Usta that cannot read the newer history, it offers the copy and says what is in it and what is missing. Nothing is deleted.
- Your session history can be read only by you, not by other accounts of this Mac.

## Progress

- 2026-12-25. **A copy before every update of the store.** `Store::open` copies the database with SQLite's backup API into `copies/` beside it, before the first migration and only when there is one. A copy is called `usta-v<schema>-<UTC time>.db`; the three last ones are kept, and nothing else in the folders is counted or touched, also not the copies a person made. Without a copy no migration begins (`StoreError::NotCopied`): no room and "could not be copied" have their own words, and Usta tries again by itself. Before the room is measured, what a kill left of a copy is removed, and a last copy that equals the store is enough: both are compared page by page, without a second copy. An update that fails again and again does not push the older copies out. Only names that Usta gives itself are ever deleted, and the rights of a `copies` folder somebody else made are left alone.
- 2026-12-25. All migrations of one start are one transaction now. A kill in the middle leaves the old schema, never one in between; a test kills a process with half an update on the disk.
- 2026-12-25. **The way back.** An older Usta that meets a newer schema looks for the newest copy it can read (`way_back`), counts what is in it and what was begun or went on since, and `go_back` puts the newer file aside under its day, as "Start a new history" does. `quick_check` passes over a hurt copy, the next older one is offered. The copy is migrated and checked before anything is moved, room is looked for first, and whatever stops it leaves everything in its place and no half made file. A copy dated in the future counts as older than one of today: the clock was set back. This works from this version on: 0.5.0 and older do not know the folder.
- 2026-12-25. The database, its `-wal` and `-shm` and the copies have the mode 600, the data folder 700 (`ade_core::disk`). A folder given with `--data` is closed only when Usta made it: it may be a folder of others.
- 2026-12-25. A deleted session stays in the copies until they are replaced, and the question says so. Deleting it there too would mean to write into the one file that is kept so that nothing writes into it.

## Design

- **The history does not open** (`fault::alone`): when there is a copy, the second answer to "A newer Usta wrote your session history" is "Use the copy…" instead of "Start a new history". It opens a question with the moment of the copy as its title, what is in the copy, what is missing there and what stays; the button is "Go back".
- **A long copy** (`home::still_reading`): the window stays empty while the history opens; when a copy takes longer than a second, one quiet line in the middle says "Copying your session history".
- Delete and Remove project say that a copy from before an update keeps the history until newer copies replace it.
