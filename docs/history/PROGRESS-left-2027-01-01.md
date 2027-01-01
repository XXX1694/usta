# Usta, history: the lines that left `docs/PROGRESS.md` on 2027-01-01

When the history moved out of `docs/PROGRESS.md`, these lines did not move with a section: each was replaced there by a shorter or a truer one. They stand here as they stood, so that no line is lost. History: nobody reads this file whole.

## The head, Current focus and the working notes

Replaced by a pointer to `.claude/skills/verify-usta/SKILL.md`, to `CLAUDE.md` or to the test that holds the fact, or said anew because a path or a count had moved.

Source of truth for the state of the build. Update after every milestone. Keep it short.
The map of everything a person can meet is `docs/SCENARIOS.md`: 207 rows, none open, 18 not checked with the reason (a second Mac, a real server, permissions of macOS). What is known and not repaired stands in Known issues.
Whoever resumes starts from Needs the user and Known issues. Frame times are in The look «Лист», the reader and the drawings, the speed of the tools in Speed, in short. The report on the first build, phases 0 to 7, is `## Итог` at the end.
How to run: `./scripts/check.sh` is the whole check; `cargo run -p ade-ui` opens the real store in `~/Library/Application Support/Usta/usta.db`; `--demo` plays the scripted feed with no store; `--data <file>` uses another store; folders given as arguments are added as projects; `--smoke` never opens the user's store.
Working notes for whoever resumes:
- A full check from an empty folder leaves 3.4 GB in `target/`; incremental builds are off (Foundation → Tests).
- Look at the app without taking focus: build with `--features driver`, then `GPUI_KIT_DRIVER=stdin GPUI_KIT_DRIVER_SIZE=1440x900 target/debug/ade-ui < script.txt` with `wait <ms>`, `click <x> <y>` or `click id:<element id>`, `type <text>`, `screenshot <file.png>`, `quit`. Element ids are in `crates/ade-ui/src/ids/`. Every `cargo test` or `cargo build` without the feature replaces that binary; a build without the driver refuses to start when `GPUI_KIT_DRIVER` is set (`offscreen.rs`), so a script never opens a real window.
- A driven run never puts a window on the screen: with `GPUI_KIT_DRIVER` set the app runs on `offscreen::platform::Unseen`, which asks for every native window not to be shown, keeps its own clipboard, opens no pages and answers file dialogs with nothing. Everything that opens a window takes its application from `offscreen::application()`; a test in `offscreen/mod.rs` keeps it so.
- Frozen states of the demo: `--demo --scene <chat|chat-start|home|permission|permission-edit|plan|question|preview|phones|drawings>`. The data is in `crates/ade-core/src/demo/scene/` (roles, beats and cues; ids and times never change), `crates/ade-ui/src/stage/` sets it up: stand-in agents so the composer is live, a stand-in git view made of the edits in the feed, and the answers to cards and messages. `time::hold` stops the wall clock.
- A script can move the clock of the app: `USTA_SCRIPT=<file or ->` beside `GPUI_KIT_DRIVER=socket:<path>`. `wait` moves the time of every timer and animation by exactly that much, `record start <file.mp4> [fps=60] [crop=x,y,w,h]` and `record stop` film every frame of it, `next` plays the next step of a scene. Two runs give the same picture. Only the kit's scroll bars read the real clock (`gpui-base` `scrollbar.rs`), so the script lets them fade before a still and before a recording.
- The driver also takes `key <keystroke>`; `type` goes through the input handler, so it reaches a focused terminal exactly like typing.
- The driver also runs on a socket: `GPUI_KIT_DRIVER=socket:<path>` and one command per connection (`printf 'click id:composer\n' | nc -U -w 4 <path>`), which lets a check look at a screenshot before the next step. The socket path must stay under about 100 characters.
- A global `cx.on_action` handler runs while the window that got the key is being updated, so it cannot update that window through its handle; wrap the work in `cx.defer` (`crates/ade-ui/src/shortcuts.rs`).

## Known issues, in the words from before they were held against the code

Each was partly repaired or named a screen that has changed; `docs/PROGRESS.md` → Known issues says what is alive of it.

Gone through against the code on 2026-12-26, on 2026-12-28 for 0.12.0 and on 2026-12-31 for 0.13.0 by what the notes of their branches named: what was repaired is gone from here, what is known and alive stands in one line each. The reasons and the numbers of what came with a release stand in its section above.
- The 8 px of a line of Home outside its inner row open the session on a click and show no press. The 29 rows that take the kit's plain hover (files, the team, the board, slash commands) have no pressed ground.
- Install and update, what is left of Б-38: a line in `.git/info/exclude` from 0.11.0 or earlier reads like one a person wrote and stays; the thirty days are counted by the clock of the wall; a read-only settings file is written through; a worktree moved by hand is found only beside its old place or beside the project; after a restart a plain terminal in a project Usta was taken out of brings its lines back; the halves that live in `ade-release` wait for a Mac.
- An update from 0.11 to 0.12 or to 0.13 opens no "What is new" of their own: `news/told.rs` has no piece for these two. The row in About tells them.
- The first start keeps the whole strip; which doors belong there is the owner's to pick.
- **No real phone was ever on the cable** (Б-87): everything about phones ran against pretended `adb`, `devicectl`, `ioreg`, `xcodebuild` and `flutter`, with answers written from documentation. An Android phone is a row of screenshots and takes plain Latin text only; an iPhone has no picture, no touch, no erasing, no permissions and no film.

## Needs the user and Known issues, lines that pointed at a section of the one file

The same words in `docs/PROGRESS.md` now name the file, or say the fact itself.

2. **`timeout` — optional.** `CLAUDE.md` runs the smoke check as `timeout 60 cargo run -p ade-ui -- --smoke`. Unblock: `brew install coreutils`. Without it the `perl` form from Decisions is used.
8. **Screen Recording permission — settled, not needed.** The live picture of a simulator is its own framebuffer (Decisions).
- **The switch for the closed lid is off and was never proven on a real MacBook** (Б-48, recipe in issue #96). macOS may refuse the request or say yes and do nothing, which Usta cannot see. If the host and its parent are killed in one moment while the lid is held, a closed MacBook stays awake until it is opened and put to sleep, restarted, or Usta starts again. Another program that holds the lid the same way and Usta undo each other. The rest is in its section above.
- The words of 0.12.0 in Kazakh were written by agents and read by no speaker (Б-12): `panel` `not_on_this_mac`, `not_followed_live`; `team` `nobody_starts_again`, `ask_again`, `again_draft`; `git` `commit_stopped_by_hand`, `push_stopped_by_hand`, `commit_still_runs`, `push_still_runs`, `is_stopping`; `taking` `own_commits`, `join`, `both_change`; `fault` `one_only_answered`, `some_only_answered`, `free_worktrees`, `claude_settings_are_a_link`, `usta_writes_through_no_link`; `settings` `glass`, `desktop_through_the_window`, `glass_clear`, `glass_tinted`, `glass_off`, `written_again`, `leaves`, `go`, `written_anew`, `stay_as_they_are`, `line_stays`, `nothing_to_take_out`, `lines_come_again`; `projects` `its_sessions_and_their`, `files_stay`, `settings_come_back`, `settings_go`, `settings_written_anew`, `settings_stay_as_they_are`, `line_stays`; `sidebar` `settings_are_a_link`; `versions` `glass`, `moves_softly`, `several_answers`; `home` `waits`, `waits_for`; the headline of the release. Those of 0.13.0 are named by each branch in its section above, and with them `versions` `islands`, `by_voice`, `by_cable` and its headline.
