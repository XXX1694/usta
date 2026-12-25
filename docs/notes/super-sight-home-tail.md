## Changelog

- A session that changed files and still has a step of its plan open stands under "Ready" on Home with "1 step left" and Review.

## Progress

- `signal/line.rs`: a turn that edited files is `Ready` even when steps are left ("2 steps left"); a turn that changed nothing stays `Answered` ("Answered, 1 step left").
- `Cockpit::has_edited` answers `None` until the talk of a session is read. The size of a change of a folder that several sessions share stands only beside who is known to have made it, so after a restart it is not shown until the talk is read.

## Design

- State 26 of the row (steps are left after a change) has the check of "Ready", not the quiet one.
