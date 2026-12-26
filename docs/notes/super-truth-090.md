## Changelog

### Changed
- A commit carries one line. When the request is longer than that line, "Add the request" stands under the message: a press puts the whole request into the field, where you see all of it and can change it. What stands in the field is what goes.
- "Continued" stands in the chat only for a press on Continue or for Usta itself. The word "continue" that you typed is your message, and the Up arrow brings it back.

### Fixed
- A file that somebody changed in another editor while the tests ran is "not checked", not "Tests passed. Nothing changed since".
- What you saved in Code while the checks ran is still "not checked" after Usta is opened again.

## Progress

- 2026-12-26. A write during the checks is theirs only when a check that may write ran at that very moment (`ProvenCheck::may_write`, `cargo fmt` may, `cargo test` may not), or when the file was not there before them: it was born after the first check began, the agent did not edit it, and no point of the session taken before its birth holds it (`proofs/writes.rs`).
- A check Usta does not know, such as `./scripts/check.sh`, counts as one that may write. A file that is gone is told by its folder, so a deletion during any check is still forgiven.
- A lock file that `cargo test` rewrites was there before: after a new dependency the work is "not checked" until the checks run once more.
- A proof asks the notes of Code (`Checkpoints::last_saved_by_hand`) for the last save by hand since the request, both when it is written and when it is read.
- The feed tells who said "continue" by `TraceEvent::agent`, which the window sets to `usta`. It knows the press itself (`OwnWords::was_pressed`), keeps the last 200 of them in `layout.json` (`went_on`), and reads what the host typed at night from `queue_sends`.
- "login" and "логин" keep a request out of the offer, not a line out of the name of a commit: "Fix the login page" still names one.

## Design

- The message of a commit is a field that grows from one line to twelve. Enter commits, Shift+Enter begins a new line, Down goes to the files from the end of the text.
- "Add the request" is a quiet word under the field, there only while the message has one line.
