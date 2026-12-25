## Changelog
The lines of `behind-the-links-door.md`: the last commit of this branch opens `Part::Links`.

## Progress
- The strip of running checks (`panel/changes/sheet/strip.rs`): a segment fills when its check ends, stands for 500 ms when all have passed and folds. It is still when the agent works and when motion is reduced.
- `live_pr` walks the whole way of a PR in a headless window against a real repository. It is ignored and wants `USTA_LIVE_CLONE`; `.github/workflows/live.yml` of a branch `live/forge-window` builds the program for it.
- A commit and a push in one command are a push (`cockpit/forge/told.rs`).
- `Part::Links` is open in a release. Closing it again is one line in `closed::Part::is_open`.
- In a log only the line that names the failed test is red, what was expected and what came is bright, the rest is quiet (`sheet/log.rs`). The code of the program is red only when the log says nothing more.
- The head of the chat shows the sign of the row in the list when the session has a PR.
