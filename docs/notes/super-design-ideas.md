## Changelog

- The pointer over the night of Home, and over the agents by time, shows the moment under it: one quiet line through every row and its time above.
- On the way of Changes the ring closes into a dot when a step is done, and the last word turns to Merged before your eyes.
- A branch that was merged says so in the overview of Home, flows into its base and folds away, instead of staying there as a branch that is ready.
- When GitHub or GitLab takes more than three seconds to merge or to open a pull request, a line over the button says who is still at it.
- A worktree on the page of a project opens in its place: what its session does now, where the folder lies, and the way to both.
- The checks in the overview begin with what they say: they passed, they are running, or in how many sessions they failed.
- Connections and scenarios without a project offer to add one.

## Progress

- `glance` (`crates/ade-ui/src/glance.rs`) is the one way a place under the pointer is told as a moment; the night and the score use it.
- The overview calls a branch merged only when Usta knows it (`Cockpit::branch_is_in_its_base`): its pull request was merged at the head of the worktree, or Usta saw commits of its own on it and later all of them in the base with the head unmoved (`cockpit/git/landed.rs`). A branch that took a newer base, threw its commits away, could not be counted, or was committed and merged between two looks stays as it is: what Usta does not know it does not say. The collisions keep their wider `has_landed`, which is shown to nobody.

## Design

- **The moment under the pointer** (`glance`): where several rows share one scale of time, the pointer shows one hairline in `ink.idle` through all of them and its time in the head, in `ink.muted`; what stands in the head gives way where the time needs the room. It comes and goes over `FAST`, belongs to the pointer alone and is gone with the next key, and never turns the scale itself.
- **A merged branch** stands in the overview for `DONE_STANDS` with the word Merged while its dot runs into the trunk, then folds over `LEAVES`. A branch that is gone for another reason only folds.
- **A step of the road that is done**: its ring closes to the dot over `TURN`; only the last word changes, the old one is gone before the new one comes.
- **A row that opens in its place** holds only what the row does not say, its acts stand at the right, and one of them is open at a time. From a key it is open at once.
- **The checks of the overview** have no name of their own: the line over the strip says what they came to. It is in full ink only when a check failed.
- **A line about a server** (`CHANGES_SERVER_WORKS`) stands over the button after `waits::GIT_RUNS_LONG`, as the one about a long commit does, without `Stop`: what a server has begun nobody here can take back. No share of the work is shown, because nobody tells it.
