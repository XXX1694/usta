## Changelog

### Fixed

- The bar no longer says "Checks passed" about edits nobody checked: after you stop an agent, after a limit cuts its turn short, or after you edit a file yourself, it says "Not checked", as Changes does.
- Files you brought back are not told as tested any more.
- Two sessions that collide stay told on Home, and an open row stays open, when git cannot be read for a moment.

## Progress

- 2026-12-26. **A pass is told only while the checks hold** (`Proof::checks_of_the_project_hold`). The bar took a bare `GateStatus::Passed` over an open proof, so a turn that was stopped, or an edit of the person, stood beside "Checks passed". The bridge now forgets the pass of an earlier turn when a turn is interrupted, fails or goes back to a point (`forgets_the_pass`, `files_went_back`).
- `cockpit/collisions/book.rs`: a copy that could not be read keeps what was known of it; before, one failed read took the row off Home and folded it.
- The demo of three devices in the tests runs by the frames of the window (`Beats::by_hand`), not by the wall clock: on a slow machine the run ended before its pictures were drawn.
