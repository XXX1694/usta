## Changelog

- Before a leave, a settings file that held only Usta's lines is deleted only when Usta knows it made that file; without a record the empty file stays.
- The question before a leave names a worktree whose settings cannot be read, and says those files stay as they are.
- When a file in a worktree goes because it held only Usta's lines, the question says it goes, not that it "loses Usta's lines".
- A failed install into a worktree still hides the settings file from git and notes the line, so a later leave can take it.
- An install that cannot keep aside what stood there names Usta's data folder, not the project's settings file; if the hooks are already there, the window does not say it cannot hear Claude.
- While an update is checked, the bar names each step: checking the file, opening the image, copying as `.Usta.app.update`, trying the new copy.
- A quiet update that fails at a quit is shown as a failure, with its own words when the failing step was quit, exchange or start.
- A restart for an update asks about resting agents too; waiting for work to finish ignores resting sessions so the wait can end.
- Leaving every project counts an unread worktree once when that worktree is also a project.
- Removing one project names unread worktrees beside its own file change, and names both kinds of copy changes when both happen.

## Progress

- Branch `cursor/backlog-b38-install-d252`: what an agent can do alone of what was left of Б-38 after PR 71.
- **Points closed here:** 4 (UI half: quiet failures and Tool words; `why_no_rights` no longer tells people to move Usta for every folder), 5 (named phases), 8 (host half: `Installer::hides_its_settings` after a failed install into a copy), 11 (words: `.Usta.app.update` named while copying), 12 (resting agents in `Holding`), 14 (unread copies on `Steps` and in the leave question), 18 (`Was::Unknown` + empty → keep `{}`), 19 (shelf path in `BridgeError::NotKept`; no false "cannot hear" when `Health::Installed`), 20 (`gone_in_copies` wording).
- **Left for the owner:** 1 (where to show `would_install` before add), 15 (leave until next Claude vs until Install hooks).
- **Left for a Mac / signing:** 2, 3, 21 and the Mac-only halves of 4/5/11 (`ade-release` integration: finish, hang, host after swap, mark on a full disk).
- **Left as known debt (not closed):** 6 (formatting / read-only rewrite), 7 (`.git/usta`), 8 (ask once about unmarked 0.11 lines), 9 (wall-clock thirty days), 10 (symlink edge cases), 13 (stale Remove knowledge / sessions in the question), 16 (moved worktree), 17 (bare / submodule).
- Proof on this Linux VM: `cargo fmt --check`; `cargo clippy -p ade-bridge -p ade-core -p ade-project -p ade-words --all-targets -- -D warnings`; `cargo test -p ade-bridge --test all leave_truth` (5), `kept_before` (10), `the_line_stays` (2), `--lib` (194); `cargo test -p ade-ui --lib release::` (18); `cargo test -p ade-ui --test all farewell` (14); `cargo test -p ade-words --lib` (1). Mac-only crates (`ade-release`, `ade-host`, `ade-devices`) are proven by pushing the PR head to `super/ci-b38-install` (check.yml); a new commit is required because re-pushing an already-known SHA does not start Actions.
- Merged `origin/beta` after #51 and #79: only conflict was `ade-core` `free_space` helper naming — kept beta's `space`. Pre-merge Mac check green on `5f2b15da5` (run 52709084198).

## Design

- **Empty without a record stays.** `Installer::leaves` deletes an empty settings file only for `Was::Absent`; `Was::Unknown` writes `{}` back (`Does::Changes`).
- **Unread copies are part of the plan.** `Steps::unread_copies` holds worktrees whose leave plan failed to be read; `Farewell` counts them as `unread`.
- **Whole-file removal in copies is its own count.** `Farewell::gone_in_copies` vs `in_copies`, words `go_in_copies` / `copies_go_too`.
- **Shelf refusal names the shelf.** `BridgeError::NotKept { path: shelf folder }`.
- **Host exclude goes through the installer when install failed.** `Installer::hides_its_settings` writes the line and notes it; successful install already did.
- **Update phases on `Going`.** `Phase::{Hash, Image, Copy, Trial}` shown while `is_checking`.
- **Resting agents are held.** `Holding::resting` from `Counted`; the restart question names them. `Holding::is_ready_to_restart` ignores resting so a patient wait can finish.
- **Unread copies that are projects.** `would_remove_all` drops roots listed in another plan's `unread_copies` as well as `copies()`; `Steps::stands_for` still counts those unread roots that are projects.
