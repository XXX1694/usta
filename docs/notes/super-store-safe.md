## Changelog

- Before an update changes your session history, Usta keeps a copy of it, the three last ones. When you go back to an older Usta that cannot read the newer history, it offers the copy and says what is in it and what is missing. Nothing is deleted.
- Your session history can be read only by you, not by other accounts of this Mac.

## Progress

- 2026-12-25. **A copy before every update of the store.** `Store::open` copies the database with SQLite's backup API into `copies/` beside it, before the first migration and only when there is one. A copy is called `usta-v<schema>-<UTC time>.db`; the three last ones are kept, and nothing else in the folders is counted or touched, also not the copies a person made. Without a copy no migration begins (`StoreError::NotCopied`): no room and "could not be copied" have their own words, and Usta tries again by itself. The same history is not copied twice, so an update that fails again and again does not push the older copies out.
- 2026-12-25. All migrations of one start are one transaction now. A kill in the middle leaves the old schema, never one in between; a test kills a process with half an update on the disk.
- 2026-12-25. **The way back.** An older Usta that meets a newer schema looks for the newest copy it can read (`way_back`), counts what is in it and what was begun or went on since, and `go_back` puts the newer file aside under its day, as "Start a new history" does. The copy is migrated before anything is moved, so a copy that does not open moves nothing. This works from this version on: 0.5.0 and older do not know the folder.
- 2026-12-25. The database, its `-wal` and `-shm` and the copies have the mode 600, the data folder 700 (`ade_core::disk`). A folder given with `--data` is closed only when Usta made it: it may be a folder of others.

## Design

- **The history does not open** (`fault::alone`): when there is a copy, the second answer to "A newer Usta wrote your session history" is "Use the copy…" instead of "Start a new history". It opens a question with the moment of the copy as its title, what is in the copy, what is missing there and what stays; the button is "Go back".
