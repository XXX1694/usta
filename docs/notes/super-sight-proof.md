## Changelog

- When Claude finishes, one line under its last words says what was checked and what was not: "Tests passed. Nothing changed since.", "Not checked. Nothing ran after the last change.", "Tests failed. Analyze passed.". A click shows every check, its command and its time. The same line stands above Commit in Changes.

## Progress

- `Proof::evidence()` makes the line and its tone; green only when `is_proven()`. The worst wins: failed, could not check, not checked, passed.
- `ProvenCheck.ended` and `TracePayload::Gate.ended` (`Ended`) keep how a check ended: a check that did not start, ran out of time, had no time left or was stopped is no longer called failed. An old row without it reads as before.
- The window hears `BusEvent::Proof` and, after a restart or when git sees a change, reads the last proof from the file the bridge writes (`ade_bridge::latest_proof`). No table was added. A file touched after the proof makes it outdated.

## Design

- **The proof of a turn** stands under "Done in", `type_body`, its sign in the margin: a green check proven, an empty square not checked, a dash could not check, a red cross failed. It is there while the session rests and goes with the next request.
- "passed" stands only beside the name of what passed and is never the first word of a line about something that did not.
