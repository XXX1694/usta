## Changelog

- In a narrow window (`880x640` and `1000x700`), opening a file with a merge conflict now keeps the first conflict and its choice buttons in view without scrolling (Б-32).
- `Services` appears in `⌘K` as soon as a project with a compose file starts, without opening Preview first (Б-33).
- The update trial script packs `usta-host` into `Usta.app`, checks that it runs, and refuses to proceed without it (Б-34).
- On a `1440` window with the side panel open, the merge bar's settled-file count stays unclipped because its buttons wrap onto a second line (Б-37.1).
- `Open file…` in the code editor now ignores folders returned by the dialog during an unfinished merge instead of opening them as non-text (Б-37.2).
- The pull-request row labels its forge link with the forge name instead of showing two identical external-link icons (Б-37.3).
- In the night queue, reverting an edit now updates the row's status word and the header summary (Б-37.5).
- A normal merge (`merge_here`) now reserves incoming added paths so ignored files are not overwritten in a race (Б-37.6).
- The bottom bar no longer repeats a past "Tests passed" verdict after a plain question (Б-37.7).
- Unreadable workline history now backs off (5s, 15s, 60s) and stops instead of retrying forever (Б-37.8).
- Install summary validation now rejects brace expansion (`{...}`), glob characters in option values, and `python`/`python3` invocations where `-m` does not sit directly before `pip` (Б-37.9).
- In a narrow editor (`880` wide), the conflict hint ("or edit your line") moves to its own row so it is not clipped (Б-37.10).
- During a commit of 1–3 files (without the file index), leaving file headers stay at their real rows without overlapping (Б-37.11).
- The English uneven-splits demo scene now uses English prompts and replies throughout (Б-37.12).

## Progress

- Completed agent-doable small backlog items on `super/backlog-small`: Б-32, Б-33, Б-34, and all 12 items of Б-37 (item 4 verified `View -> Code` and `Past versions` in tab and file context menus with automated tests).
- Left Б-35 and Б-12 untouched because both require owner participation.
- Verified `scripts/update-trial.py` locally with `python3 -B -m py_compile` and a dummy invocation confirming it refuses to run without `usta-host`; full `.app` bundle execution happens on macOS CI (`.github/workflows/update.yml`).
- Linux container notes: pre-existing Linux-only clippy warnings (`crates/ade-core/src/disk.rs`, `crates/ade-git/tests/all/include_again.rs`, and macOS-gated `ade-ui` files) and environment-bound tests (`open_files` `RLIMIT_NOFILE`, `/bin/zsh`) were left untouched.

## Design

- **Narrow conflict framing (Б-32)**: `CodePage::render` (`crates/ade-ui/src/editor/page.rs`) and `CodePage::in_two` (`crates/ade-ui/src/editor/page/areas.rs`) now call `places_in` before `shows_where_it_goes`. `Document::makes_room` (`crates/ade-ui/src/editor/document/rooms.rs`) skips scroll adjustment when a navigation is pending (`keeps_place = self.going.shows.is_none()`) or when row counts did not change (`(after - before).abs() > f64::EPSILON`). `going.rs` waits until `input_bounds().size.height > px(0.)`, computes the full `site_span`, and positions it via `shows_site` (`bringing.rs`) so both the conflict lines and choice buttons remain visible.
- **Night queue revert detection (Б-37.5)**: `Cockpit::a_person_reverted` stamps `proofs.saved` and refreshes stored proof entries, and `Cockpit::changed_since_night` checks `proof.changed_at > Some(proof.ended_at)` or a `saved` timestamp after `morning.made_at` / `proof.ended_at`. Screen files whose proof is `Tone::Open` before any device check are not flipped to "Not checked" without an actual edit or revert.
- **Merge path reservation (Б-37.6)**: `ade_git::join::reserve::Reserved` was broadened to `pub(crate)` so `parted::merge_here` holds the same reserved-path guard across `git merge` as the join flow, dropping it once the merge command finishes.
- **Workline read backoff (Б-37.8)**: `cockpit/worklines.rs` tracks retry attempts per session in `Worklines::tries` with `READS_AGAIN = [waits::HISTORY_AGAIN, 15s, 60s]`, resetting on success, `forget`, or `is_read_anew`.
