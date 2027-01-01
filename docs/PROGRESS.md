# Usta — Progress

Source of truth for the state of the build. Update after every milestone. Keep it short.

## Phases

| Phase | Status | Commit | Notes |
| - | - | - | - |
| 0 Bootstrap | Done | `7d8d477` + toolchain | Audit, skills, guides, versions. Rust 1.100.1 installed by the user on 2026-12-19; versions re-checked with `cargo info`; coding and design guides read in full. |
| 1 Walking skeleton and cockpit shell | Done | `fa8b8b0`, `f7dc2d8`, `a49a08e` | `ade-core` (55 tests) and `ade-ui` in the Paradev-style layout (28 tests). Reviewed by `phase-reviewer`: every criterion met, its three required fixes and five of the optional ones are in `a49a08e`. |
| 2 Session terminals | Done | `058e439`, `c15a77e`, `fc4f0a0`, `dd8aad9`, `e04311b` + review fixes | `ade-terminal` (PTY, grid model, input encoding, 38 tests), `ade-project` (stack detection, 8 tests), project order and removal in `ade-core`, and in `ade-ui` the terminal view, session terminal tabs, Add project, New session and the SQLite store behind the window. Reviewed by `phase-reviewer`: pass with one required fix (an ended session with a running terminal was evicted), fixed with five of the optional ones. `htop` is not installed, see Needs the user 6. |
| 3 Claude Code bridge and live chat view | Partial | `428dd9e`, `d77cf17`, `a679323` + review fixes | `ade-bridge` (hook endpoint, installer, status line, transcript tail, engine; 35 tests) and in `ade-ui` the live chat, composer into the PTY, mode picker, permission and question cards answered through hooks, Resume, notifications, quit warning with a store flush, history from the store, resync after a lag. Checked live against the real `claude` 2.1.353 (see Phase 3 state). Partial for one reason: Codex chat mode through ACP is not built, see Needs the user 5. |
| 4 Git and worktree pool | Done | `fbdd9f4`, `8a43927` + review fixes | `ade-git` (status and Git Pulse numbers, diffs by file and hunk, stage, commit, hunk revert with a backup patch, file discard, watcher, push and compare link, the worktree pool with seeding, recycle, merge, GC and disk usage; 83 tests on temporary repositories) and in `ade-ui` the Changes panel on git (unified and side by side, `Viewed`, Stage, Commit, Revert, Open PR, comments on a line into the composer), worktrees in New session, Merge, Resume in a worktree and the Worktrees tab of Project settings. Reviewed by `phase-reviewer`: seven required findings, all fixed with three of the optional ones. Looked at under the offscreen driver on a throwaway repository (see Phase 4 state). |
| 5 Project profiles, agent kit and gates | Done | `8363b4b`, `c8618b3` + review fixes | `ade-project` (config, approved checks and run commands, check runner, agent kit, prompt importer, suggestions per stack), the Stop hook in `ade-bridge`, and in `ade-ui` Project settings (Run, Checks, Agents and skills), Run / Setup, the Runtime tab and the web preview. Reviewed by `phase-reviewer`: six required findings, all fixed with nine of the optional ones. Seen live with the real `claude` 2.1.353 (see Phase 5 state). |
| 6 MCP server and devices | Partial | `6894ebf`, `01b502b` + review fixes | `ade-mcp` (the MCP server Claude Code talks to, 15 tools, the screenshot gatekeeper) and `ade-devices` (web through a headless Chrome, Android through `adb`, iOS through `simctl` and AXe), the tool route in `ade-bridge`, and in `ade-ui` the live frame and the QA card in Preview. Seen live for web and for Android on this Mac (see Phase 6 state). iOS was proven later on a real simulator, and the live screens replaced the polled frames (Live devices below). Partial for one reason: a run on a device by the interactive `claude` inside Usta has not been seen yet (Needs the user 10). Reviewed by `phase-reviewer`: five required findings, all fixed with six of the optional ones (Decisions). |
| 7 Polish and dogfooding | Done | `2d361f7`, `025f61f`, `6d77e63`, `a3ced18`, `b441aad` + review fixes | The command palette, Settings, keyboard navigation, measured frame times and memory with one hot spot fixed, end-to-end tests through the real hook script, git and the store, and one improvement written by Claude Code inside Usta (`a3ced18`), whose run showed two defects that are fixed. Reviewed by `phase-reviewer`: the four items are real; two required findings, both fixed, and five of its optional ones (see Decisions, Phase 7 review). Frame times are CPU time of a frame, not frames on the display (see Known issues). |
| Design pass | Done | `3456952`, `77679e5`, `29d1cb6`, `f3446af`, `3e688c3` + review fixes `fa2b76a` | Spacing, radius and type tokens on a 4 px grid; one outline icon set with a glyph per tool, stack and agent; Usta's own highlighter for Markdown code, tool details and diffs (unified and side by side, 2 px stripes and a 10 % tint); a breathing agent mark, thinking dots, rows that slide in, folding rows and groups, a soft accent glow, Reduce motion in Settings; Home in attention order, turns as blocks, a grouped composer. Frame times before and after under Phase 7 state → Design pass. Reviewed by `phase-reviewer`: four required findings, all fixed (Decisions, design pass review). |
| Living look, 0.1.0-beta | Done, on branch `beta` | see `git log main..beta` | The owner chose a turquoise accent, the embers mark and a living code background from screenshots and a browser prototype; every repeating animation steps on one shared 40 ms clock. README, CHANGELOG and the tag `v0.1.0-beta`. Frame times under Phase 7 state → Living look. |
| Design pass 5, orchestrator, stability | Done, on branch `design-pass-5` | `git log beta..design-pass-5` | Asked for by the owner on 2026-12-22. New sessions run the latest Opus with High effort and orchestrate. Four audits by reading (window, engine, missing functions, design), most findings reproduced by a red test before the fix, a few covered by a test written with it. The look rebuilt on a ladder of surfaces; what changed is in `CHANGELOG.md`, the rules in `docs/DESIGN.md`. Seen live with the real `claude` 2.1.353: see Decisions, 2026-12-22, and the last section of `.ade/docs/claude-code-notes.md`. Two independent reviews of the merged work found 13 must-fix defects; all are fixed with tests. |
| Live devices, step 1 | Done, on branch `claude/admiring-mirzakhani-4885d3` | `git log --oneline e8b330c..` | The contract of a live screen (`ade-devices/src/live`), the Metal worker, the view with its hand, the flat body, the moving demo phone (`ade-ui/src/glass`), the sidebar and the chat cached. See Live devices below. |
| Live devices, step 2 | Merged into the same branch | `git log --oneline 39877fa..` | The simulator's own screen through a helper process (`ade-devices/src/ios/live`), the emulator's through gRPC (`ade-devices/src/android/live`), both with their real shape (`live/shape.rs`), fallbacks that say why. See Live devices below. |
| Live devices, step 3 | Done, on the same branch | `git log --oneline ee5e99c..` | The agent's cursor: acts told by the toolbox (`ade-mcp/src/toolbox/acts.rs`), the proven match of a call and its agent, `agent_look::sign_of`, the overlay (`ade-ui/src/glass/cursor`), Take over (`ade-devices/src/live/hold.rs`), two scenes with real calls (`preview`, `preview-pair`). See The agent's cursor below. |
| The device board | Done, on the same branch | merges `50705f1`, `58b718b`, `aac0e00` | `ade-board` (scenarios, the runner, the limit, differences, reports, films), five tools for the agent, the view in `ade-ui/src/board`. A real run of six lanes on a page, a simulator and an emulator caught the planted fault. See The device board below. |
| The look «Лист» | Done, on the same branch | merges `f398819`, `5a35d1d`, `4ba32af` | Every screen on the black sheet, icons for roles, a second round after an independent look at the stills. `docs/DESIGN.md` and the gallery follow it. |
| Independent review of the devices' code | Done | merge `9927f54` | 6 major and 7 minor findings, 13 of 13 fixed with tests. Two suspicions stay open, see Known issues. |
| Fewer words | Done, on the same branch | merge `d63830e`, then `bb075ad..c46a41f` | Of 761 texts 192 are shorter, 43 are gone and 13 went into tooltips; Settings went from 179 words to 84. The rules are in `docs/DESIGN.md` → Words. |
| Drawings in the chat | Done, on the same branch | merge `4154360` | `ade-draw` (the model, Mermaid, SVG cleaning, the layout, charts), three tools for the agent, the view in `ade-ui/src/drawing`. Seen with the real `claude`: a diagram of the crates and a chart in one answer after 32 s. See Decisions. |
| Quick hands | Done, on the same branch | merge `d4a9646` | Acting tools answer with the new screen, many steps in one turn (`device_steps`), kept readers of both phones. |
| Second independent review | Done | `fixes-2`: merges `55aee58`, `96d8a8d`; the interface: `368be0a..ca6b9c4` | The board, the quick tools and the reader: 4 major and 7 minor findings. The new interface: 6 major and 7 minor. No critical one, all fixed. |
| The eagle | Done, on the same branch | merge `3663a6b`, then `7189606`, `e072881` | The head of an eagle is the mark instead of the embers: reads, writes, thinks, waits for you, done. |
| After the live run | Done, on the same branch | merges `22cf5ab`, `313ab71`, then `4ed071c`, `6a4efc9` | The live picture comes back by itself, a swipe on a slow Android stays a swipe, simulators go off with Usta, tools speak like a person, Preview goes with the agent, the chat is as fast as before. |
| First day, part 1: first run and failures | Done, released as 0.2.0-beta.15 | `git log --oneline 798ee1d..` | One step in the middle leads from the download to the first answer; every failure of an agent, a project, git, the history file and devices says what happened and offers one button. The map is `docs/SCENARIOS.md`. Six strangers who saw only pictures got their first answer from three starts. Two independent reviews with a second look at the repairs. |
| First day, part 2: every day, the team, the tree | Done, released as 0.3.0-beta.18 | `git log --oneline 7afb18c..7d275b6` | Ten frictions of a working day less, counted in clicks before and after. A team of agents as one list: who called whom, a bar of time under every name, a replay. The tree of commits in the sidebar, compared with `git log --graph` on random histories. Every part was reviewed by somebody who had not written it and looked at again after the repairs; two strangers read the film of a real team and the tree without a word of explanation. The hard tasks of the bench came in with the branch `harness-hard`, a new edit of the teaser with `claude/gracious-payne-334ac7`. |
| Less noise, one motion | Done, released as 0.4.0-beta.21 | `git log --oneline 70b60c7..1948022` | After the owner's own references. One spring for everything that opens, closes or folds; one question amber once in a column; one eagle on the screen; a team is one line in the chat, a tree and bars over time in the panel; Home asks one large question and takes the answer; a grey tree of commits that says what is on GitHub; buttons that answer on their own place. Counted on the same scenes before and after, two reviews with a second look, two strangers. See Less noise, one motion below. |
| Foundation, 0.5.1 | Partial | `git log --oneline v0.5.0-beta.27..` | Stage 1 of the new plan: a history that is copied before an update, journalled, paged and packed; everything the agents say is saved; the part that hears them raises itself, with a queue for every session; worktrees and merges that lose nothing; the system asks before it ends Usta; one command checks everything and only a tag publishes. See Foundation below. Partial while the memory with 20 live terminals still grows (F-13). |
| Agents without the window, 0.7.0 | In progress | `git log --oneline v0.6.3-beta.33..` | A host that keeps the agents when the window closes, a queue for the night and its morning, pull requests up to the merge, services and logs of servers, the knowledge of a project, the bar at the bottom and the polish of Home, the chat and Changes. See 0.7.0 below. The code behind a door (`crates/ade-ui/src/closed.rs`) is not in the changelog. |
| The code inside, 0.8.0 | In progress | `git log --oneline v0.7.0-beta.34..` | The files of a project, the editor, search and replace, language servers, Vim keys, merge conflicts, the reason of a line, sessions that will collide, a conversation that goes on separately, the repair of a pull request on request, trust in a folder. See 0.8.0 below. |
| Trust in the work of agents, 0.9.0 | In progress | `git log --oneline v0.8.0-beta.35..` | One pass over all that waits, the look of a screen before and after, pointing at an element, the message that broke a check, a rule out of a message, a question on the side. See 0.9.0 below. |
| The phone, several ways, other agents, 0.10.0 | In progress | `git log --oneline v0.9.0-beta.36..` | A session on the phone, one task done several ways, agents that speak ACP, tasks on a schedule, a database for every worktree. See 0.10.0 below. |
| The line of work, 0.11.0 | In progress | `git log --oneline v0.10.0-beta.37..` | A chat as one line of requests, "Asks you", nothing lost at a commit or a merge, merged work brought into the project, a walk of every release the way a person starts it. See 0.11.0 below. |
| Glass and what moves, 0.12.0 | In progress | `git log --oneline v0.11.0-beta.38..` | The window as glass with three flat islands, a colour and a sign for every session and a warm sheet under what waits, motion that moves only what changed, several answers in a card, a commit and a push that can be stopped, an Usta that leaves a project as it was, files that go back without writing over a neighbour, and the ten debts of the list closed. See 0.12.0 below. |
| Islands without a sidebar, 0.13.0 | In progress | `git log --oneline v0.12.0-beta.39..` | Home as islands in lanes with an overview and a command island, a strip of pills in place of the sidebar, commits and files as tabs, Settings as islands, islands that travel; phones on a cable, for the person and with a card for the agent, proven on pretended devices only; a voice for every field, recognized on this Mac; a message into the turn that runs, find in a chat, saved requests, issues and lists for the night, the price of MCP servers; Usta that leaves a project letter for letter; a switch for the closed lid, off and not proven on a real MacBook (Б-48). See 0.13.0 below. |
| The voice by one press, 0.13.1 | Done but for a live microphone | `git log --oneline v0.13.0-beta.40..` | One press begins a dictation and the next one ends it, the words stand in the field as they are said, the language is heard sentence by sentence. Proven on recordings. See 0.13.1 below. |
| The screen of a phone, 0.14.0 | Done but for real phones | `git log --oneline v0.13.1-beta.41..` | The screen of an iPhone on a cable, live video of an Android phone through the scrcpy of the person, an update that hangs goes back, a night that loses no task, islands that move whole, measurements on a Mac of GitHub. Phones proven on pretended devices only. See 0.14.0 below. |

Status values: `Not started`, `In progress`, `Done`, `Partial`.

## Current focus

One release at a time instead of many small ones (the owner, 2026-12-26). 0.13.0 carries the look the owner chose on 2026-12-28 to its end, islands without a sidebar and their motion, and what the open issues asked for that needs no hand of the owner: phones on a cable, a voice, the chat, the night, the MCP servers. What it could not prove needs that hand: a real phone (Б-87), a live microphone (Б-75), a closed lid (Б-48), the blur behind the window (Б-42). 0.13.1 is what the owner asked of the voice after the first day with it. 0.14.0 is what the backlog held that needs no hand of the owner. What is decided and not out yet is the open GitHub Issues of the backlog. What each holds is in `.ade/runtime/super-plan/GENERAL.md`, the measure of every part in `PROMPT.md` beside it (both local). Where they and `docs/ROADMAP.md` differ, they are the newer ones.

The map of everything a person can meet is `docs/SCENARIOS.md`: 207 rows, none open, 18 not checked with the reason (a second Mac, a real server, permissions of macOS). What is known and not repaired stands in Known issues.

Whoever resumes starts from Needs the user and Known issues. Frame times are in The look «Лист», the reader and the drawings, the speed of the tools in Speed, in short. The report on the first build, phases 0 to 7, is `## Итог` at the end.

How to run: `./scripts/check.sh` is the whole check; `cargo run -p ade-ui` opens the real store in `~/Library/Application Support/Usta/usta.db`; `--demo` plays the scripted feed with no store; `--data <file>` uses another store; folders given as arguments are added as projects; `--smoke` never opens the user's store.

Working notes for whoever resumes:

- `cargo` is not on `PATH` inside agent shells; start every command with `. "$HOME/.cargo/env"`.
- A full check from an empty folder leaves 3.4 GB in `target/`; incremental builds are off (Foundation → Tests).
- Verified GPUI Kit facts are collected in `.ade/docs/api-notes.md`; read it before any UI code.
- Look at the app without taking focus: build with `--features driver`, then `GPUI_KIT_DRIVER=stdin GPUI_KIT_DRIVER_SIZE=1440x900 target/debug/ade-ui < script.txt` with `wait <ms>`, `click <x> <y>` or `click id:<element id>`, `type <text>`, `screenshot <file.png>`, `quit`. Element ids are in `crates/ade-ui/src/ids/`. Every `cargo test` or `cargo build` without the feature replaces that binary; a build without the driver refuses to start when `GPUI_KIT_DRIVER` is set (`offscreen.rs`), so a script never opens a real window.
- A new `--data` folder has no `layout.json`, so the side panel is hidden there; click `id:session-panel-toggle` or write the file first when a script needs it.
- A driven run never puts a window on the screen: with `GPUI_KIT_DRIVER` set the app runs on `offscreen::platform::Unseen`, which asks for every native window not to be shown, keeps its own clipboard, opens no pages and answers file dialogs with nothing. Everything that opens a window takes its application from `offscreen::application()`; a test in `offscreen/mod.rs` keeps it so.
- Frozen states of the demo: `--demo --scene <chat|chat-start|home|permission|permission-edit|plan|question|preview|phones|drawings>`. The data is in `crates/ade-core/src/demo/scene/` (roles, beats and cues; ids and times never change), `crates/ade-ui/src/stage/` sets it up: stand-in agents so the composer is live, a stand-in git view made of the edits in the feed, and the answers to cards and messages. `time::hold` stops the wall clock.
- Harbor's phone in the demo is a real `Device` behind a `Machine` (`ade_devices::DemoPhone`, `ade_mcp::DemoMachine`). Its screens are HTML in `crates/ade-devices/assets/harbor/`; `render.sh` there draws the PNG files again.
- A script can move the clock of the app: `USTA_SCRIPT=<file or ->` beside `GPUI_KIT_DRIVER=socket:<path>`. `wait` moves the time of every timer and animation by exactly that much, `record start <file.mp4> [fps=60] [crop=x,y,w,h]` and `record stop` film every frame of it, `next` plays the next step of a scene. Two runs give the same picture. Only the kit's scroll bars read the real clock (`gpui-base` `scrollbar.rs`), so the script lets them fade before a still and before a recording.
- `ade-ui` is a library plus a thin binary so that window tests can build the real `Shell`. Shared window-test helpers are in `crates/ade-ui/tests/all/support/mod.rs`.
- Verified `alacritty_terminal` 0.26.0 and GPUI painting / key / IME / mouse facts are in the two Terminal sections of `.ade/docs/api-notes.md`.
- The driver also takes `key <keystroke>`; `type` goes through the input handler, so it reaches a focused terminal exactly like typing.
- A UI test that runs a real PTY calls `support::use_plain_shell` first: it allows wakeups from the PTY thread (`cx.executor().allow_parking()`), binds the terminal keys and makes sessions use `/bin/sh` instead of the login shell. Tests never start `claude`: they start sessions with `AgentKind::Shell`.
- Test windows are built under the kit's `Root` (`support::open`), because dialogs and notifications need it.
- The driver also runs on a socket: `GPUI_KIT_DRIVER=socket:<path>` and one command per connection (`printf 'click id:composer\n' | nc -U -w 4 <path>`), which lets a check look at a screenshot before the next step. The socket path must stay under about 100 characters.
- A live check with the real `claude` needs a folder Claude Code already trusts; a trust prompt is the user's to answer. Adding a project writes hooks into its `.claude/settings.local.json`, so after a check in this repository remove that file again (it is ignored by git and did not exist before).
- UI tests that need an agent use `support::use_fake_agent`: a shell script in the place of the login shell that records its arguments and `USTA_SESSION` to files and then echoes its input with `cat -v` in raw mode, so `^M` and `^[[Z` are visible on the screen.
- Verified Claude Code facts (hook payloads, decisions, modes, transcript lines) are in `.ade/docs/claude-code-notes.md`.
- A global `cx.on_action` handler runs while the window that got the key is being updated, so it cannot update that window through its handle; wrap the work in `cx.defer` (`crates/ade-ui/src/shortcuts.rs`).
- Build output of `ade-ui` can still grow with rebuilds with and without `--features driver`, above all with `CARGO_INCREMENTAL=1`; `cargo clean -p ade-ui` gives it back and costs one rebuild of that crate.
- Worktree tests use `crates/ade-ui/tests/all/support/yard.rs` (a repository, a data folder and a pool under a temporary folder); the pool never touches `~/.ade` in tests.
- Device drivers are tested against stand-in `adb`, `emulator`, `xcrun` and `axe` programs (`ade-devices/tests/all/support`); the web driver also against the real Chrome in every test run (`tests/all/web_live.rs`). The real emulator check is kept out of the normal run because it boots the emulator: `cargo test -p ade-devices --test live android:: -- --ignored --nocapture` (45 s on this Mac, shuts the emulator down again).
- Usta's tools can be called without an agent: start the app with `--data <file>`, create a session, then feed JSON-RPC lines to `ade-ui --mcp --home <folder of the store> --session <session id>` (`initialize`, `notifications/initialized`, `tools/call`). A headless agent of your own attaches the same way: `claude -p "<task>" --mcp-config '{"mcpServers":{"usta":{"command":"<path to ade-ui>","args":["--mcp","--home","<folder>","--session","<id>"]}}}' --allowedTools "mcp__usta__*"`.
- A picture inside a flexible area must not rely on a percent height: `img` takes its height from its width and the picture's shape when the percent cannot be resolved, and a tall picture then paints over what is below it. `panel/live.rs` places it absolutely inside a box that has its bounds from insets.

## Phase 1 state

| Region | State |
| - | - |
| Sidebar | Home, search, groups Pinned / Working / one per project, collapsing groups, Needs-you dot, diff or age as meta. Live on demo data. |
| Home | Inbox cards with status, one-line activity, task progress, diff, `Review`; Pending toggle; quiet projects with branch, files changed and how the last session ended. Live on demo data. |
| Session view | Chat timeline: prompt bubbles, agent paragraphs, merged one-line tool rows that expand inline, gate rows, permission and question cards, pinned task checklist, usage line, composer. Live on demo data. |
| Right panel | `Changes` with per-file diffs and `Viewed`; `Preview` with surface tabs and the QA card; `Terminal`. Collapsible. |

Placeholders the roadmap allows in Phase 1, each visible in the UI as a disabled control with a tooltip or one quiet sentence:

- Composer send and attach, and `New session`: disabled until the session PTY exists (Phases 2 and 3). The permission-mode picker works against the demo.
- `Commit`, `Open PR`, `Merge slot`: disabled until `ade-git` (Phase 4, since built). `Changes` was built from the session's file-edit events until then; a folder without git still shows that list.
- `Preview` surfaces and `Terminal`: one sentence each until Phases 2 and 6.
- Data is the scripted demo feed; the SQLite store is tested in `ade-core` and gets wired to the UI with real sessions in Phase 3. Pins live in memory.

## Phase 3 state

| Criterion | State | Evidence |
| - | - | - |
| A typed task gives a live, clean timeline | Met, seen live | 2026-12-20, real `claude` 2.1.353 in this repository, the app under the offscreen driver with a temporary store: Add project wrote 20 hook groups and the status line; a prompt typed in the composer reached Claude Code and came back as the prompt bubble, a tool row, the agent's text, the AI title as the session title and the usage line. Replay of recorded payloads: `ade-bridge/tests/replay.rs`. |
| Task checklist | Met in tests, not seen live | Claude Code never offered the task tools to the model in the live runs, so `TaskCreated` / `TaskCompleted` were never fired. `ade-bridge/tests/tasks.rs` builds the payloads from the field names found in the binary; `TodoWrite` is covered there too. |
| A permission prompt is a card and can be allowed from the UI | Met, seen live | The Bash request appeared as a card with the command; `Allow` in the card ran it, and the terminal printed `Allowed by PermissionRequest hook`. `Allow always`, deny and a prompt answered in the terminal: `replay.rs`. |
| A question is a card | Met in tests, not seen live in the window | The answer format was verified against the real CLI in an earlier probe (`updatedInput` with `answers`); `replay.rs` replays a recorded `AskUserQuestion`; `attention.rs` covers `Needs you` while other events arrive and a question handed to the terminal; `window_cards.rs`, `lifecycle.rs` and `link.rs` cover the card. |
| Resume continues the same conversation after relaunch | Met, seen live | Quit, relaunch on the same store: Home listed the project with the last session and `Resume`; the click started `claude --permission-mode default --resume <id>` in the session's terminal with the earlier conversation, and the chat showed its history from the store. Test: `bridge.rs::an_ended_conversation_is_resumed_by_its_claude_code_id`. |
| Codex in chat mode | Not built: `Partial` | Needs the user 5. Codex sessions still run in the session's terminal tab once `codex` is installed. |
| Hooks health, install on Add project, cleanup on removal | Met | `ade-bridge/tests/install.rs`, `ade-ui/tests/bridge.rs`; the blank chat says when hooks are missing and offers `Install hooks`; the project menu shows the state. The Usta MCP server is installed with Phase 6, where it is built. |
| Notifications | Met in tests | `Needs you`, finish and gate failure raise an in-app notification and a system one; a click opens the session (`lifecycle.rs`). macOS shows the system one only for a bundled app, see Needs the user 7. |
| Quit warning and store flush | Met, seen live | `cmd-q` with a running terminal opened `Quit Usta?`; the first live try quit without asking, which is how the shortcut bug in Decisions was found. Flush: `ade-core/tests/bus.rs`. |

What the live check cost: two short prompts and one resume on the user's plan, on top of the two probe sessions and one resume / `/clear` run used earlier to record the payloads. The temporary `.claude/settings.local.json` in this repository and the file the agent was asked to create (`target/usta-e2e.txt`) were removed afterwards.

## Phase 4 state

| Criterion | State | Evidence |
| - | - | - |
| An agent edit appears in the diff live | Met, seen in the app | 2026-12-20, a throwaway repository under the offscreen driver with a temporary store: files edited from outside appeared in `Changes` with the counts in the header, the sidebar row and the tab (`+6 -1`, `2 files`). Tests: `ade-git/tests/watch.rs`, `ade-ui/tests/changes.rs::an_edit_made_by_someone_else_shows_up_and_one_hunk_is_taken_back`, `ade-bridge/tests/git.rs` (a turn that changed files ends `Ready for review`). Not seen with the real `claude`: the edit path is the same file watcher. |
| A hunk can be reverted | Met, seen in the app | `Revert` on one of two hunks took only that hunk back and the panel said where the old text is kept (`.git/usta/reverted/<time>.patch`). Tests: `ade-git/tests/revert.rs`, `revert_staged.rs` (a staged hunk leaves the index too, a hunk staged in another form is refused), `changes.rs::undoing_the_only_hunk_of_a_new_file_asks_before_the_file_goes`. |
| A comment lands in the agent's input | Met, seen in the app | A click on a diff line opened the comment field; Enter put `@src/rates.rs:7 why round here and not in the view` into the composer and sent nothing. Test: `changes.rs::a_comment_on_a_line_lands_in_the_message_box_and_is_not_sent`. |
| Slots recycle without losing caches | Met, seen in the app | New session with `New worktree` started a shell session in `worktree 2` on `usta/readme`; a commit made there showed `Ready to merge`, `Merge` refused while the main folder had uncommitted changes and said so, and merged once it was clean. Tests: `ade-git/tests/pool.rs`, `pool_lifecycle.rs`, `pool_holders.rs` (an ignored cache file survives the recycle; the branch stays), `ade-ui/tests/worktrees.rs`, `worktree_resume.rs`. |
| Stage, Commit, Open PR | Met; Open PR in tests only | Commit was seen in the app (`Committed as <hash>`). `Open PR` pushes to a remote, so it was never clicked in a visual check: `ade-git/tests/remote.rs` pushes to a local bare repository and builds the compare link. |
| Disk usage, GC, limit | Met | The Worktrees tab lists each worktree with its branch, holder, state and size, `Keep up to N` (1 to 4) and `Remove unused`: `ade-ui/tests/worktrees_tab.rs`, seen in the app. |

## Phase 5 state

| Criterion | State | Evidence |
| - | - | - |
| A Flutter, a web and a backend project show the right tabs and checks | Met, seen in the app | 2026-12-20, three throwaway projects under the offscreen driver with temporary stores: a Flutter project showed `iOS Sim` / `Android` and the suggested check `flutter analyze`; a Vite project showed `Web` and `npm run lint`, `npm run test`; a Go module showed `Runtime` and `go vet ./...`, `go test ./...`. Tests: `ade-project/tests/detect.rs`, `suggest.rs`. Device tabs say that the device is not connected until Phase 6. |
| A failing check makes the agent keep working without user input | Met, seen live | 2026-12-20, real `claude` 2.1.353 in this repository: a check added in the Checks tab failed after the agent's first answer, the chat showed `Gate marker failed`, the header `Checks failed`, and the agent read the output and went on by itself (it asked to run the command that creates the file the check wanted). The second Stop, with the check passing, was not seen live: allowing the agent's command is the user's click, not Usta's. It is covered by `ade-bridge/tests/gates.rs` with `/bin/sh`. |
| Imported prompts appear as skills Claude Code uses | Met; the file format seen live, the import in tests | `ade-ui/tests/kit.rs` imports a folder of prompts through the window; `ade-project/tests/kit.rs` asserts the exact `SKILL.md` text. One `claude -p` run in this repository listed a skill file of exactly that form among its skills and slash commands; the probe file was removed afterwards. The import screen itself was not looked at under the driver, because it starts with the system folder picker. |
| Setup script and Run | Met | `Setup` and `Run` in the Preview header and Play in the session header run only the approved text of the commands (`ade-ui/tests/run.rs`); the Run tab of Project settings was looked at under the driver in both states. |
| Checks run only as approved, with zero tokens | Met | Approved copies in Usta's data folder, `ade-project/tests/gates.rs`, `ade-ui/tests/project.rs`; a check under a controlling terminal is covered by a test that runs under `script` and was confirmed to fail with the old process-group code. |

What the live checks cost: one short prompt in the gate run and one one-word prompt on the small model for the skill probe (reported by the CLI as about 0.01 USD), both on the user's plan. The `.ade/config.toml`, `.claude/settings.local.json` and probe skill that these runs created in this repository were removed afterwards.

## Phase 6 state

| Criterion | State | Evidence |
| - | - | - |
| The MCP server, registered with Claude Code, with `report_progress` and the device tools | Met, seen live | 2026-12-20, real `claude` 2.1.353 (`claude -p` on the small model, registered with `--mcp-config` exactly as the dock passes it) against Usta under the offscreen driver with a temporary store: 15 tools listed, `report_progress` appeared in the chat, every call reached the app through the bridge. With Usta closed the tools answered `Usta is not running…`. Tests: `ade-mcp/tests/proxy.rs` (an MCP client through the proxy and the real bridge into the toolbox), `ade-bridge/tests/tools.rs`, `ade-ui` `terminals::preset` (the registration survives a real shell, also with an apostrophe in the path). |
| The screenshot gatekeeper is a pure state machine with exhaustive tests | Met, seen live | `ade-mcp/tests/gatekeeper.rs` checks every signal and every screenshot request in every phase against a table, and walks every sequence of six steps for a screenshot the rules do not allow. Live: a screenshot asked before any verification run was refused with the message that points to `get_accessibility_tree`; after a failed check one `failure_capture` was allowed and counted (`3 left`); after a passed run one `final_design_review` was allowed, then nothing. |
| Web: preview, accessibility snapshot, console and network failures | Met, seen live; not `gpui-webview` (Decisions) | The agent opened a local tip calculator, read the tree, typed `80` into `e3`, tapped `Calculate` (`e26`), read `Total: 92.00` and closed the run as passed; `web_console` reported nothing wrong. Preview showed the page as a live frame. Tests: `ade-devices/tests/web_live.rs` (real Chrome), `web_wire.rs`, `web_tree.rs`. |
| Android: headless emulator lifecycle, `uiautomator` dump to a compact tree, `adb` input, a stream in the viewport | Met and seen live, except scrcpy | On `Pixel_9_Pro_API35` (API 35): the agent listed the devices, started the emulator without a window, opened Settings, tapped `Network & internet` by its reference, confirmed the `Internet` row and took the final screenshot (scaled from 1344 × 2992 to 704 × 1568 for the agent); Preview showed the phone's screen and the QA card; the emulator went down within 4 s of Usta quitting. `android_live.rs` covers boot, attach to a running emulator, tree, tap, typing (`wifi 100%`), swipe, Back, a screenshot, a missing app and shutdown. The picture is a screenshot every 700 ms, not scrcpy. |
| iOS: `simctl` lifecycle, AXe tools, a stream of the Simulator | Built, not run against the real tools: `Partial` | AXe is not installed, so Usta lists iOS as not available and starts no simulator. The driver is tested against stand-in `xcrun` and `axe` programs (`ios_simctl.rs`, `ios_device.rs`, `ios_axe.rs`, `ios_ui.rs`); `simctl bootstatus <udid> -b` and `simctl io <udid> screenshot -` were checked against the tool's own help; the simulator list fixture has the shape of this Mac's `simctl list devices --json`. The AXe commands and the JSON it prints are taken from AXe's documentation and were never seen. No ScreenCaptureKit: polled screenshots. |
| Throttled frames, paused when hidden, install hints | Met | Web at most 20 frames a second, phones one every 700 ms; frames are taken only while Preview shows that device's surface (`ade-ui/tests/devices.rs` counts the frames while another tab is open); a missing tool is named in Preview and in `list_devices` with the command that installs it. |
| Acceptance: Claude Code drives a sample app with accessibility tools only, the screenshot rules hold, the live picture shows | Met for web and Android with a headless agent; not seen in the dock | The two runs above used only Usta's tools (`--strict-mcp-config`, only `mcp__usta__*` allowed). They were started outside the dock and attached to a Usta session: inside the dock every tool of Usta first shows a permission card, and that click is the user's. What the dock adds is the command line, covered by tests. |

What the live checks cost: three `claude -p` runs on the small model (reported by the CLI as 0.0097, 0.0043 and 0.0083 USD) on the user's plan. The emulator was booted four times for about a minute each and always shut down again; nothing was installed on it and no simulator was started.

## Phase 7 state

| Criterion | State | Evidence |
| - | - | - |
| Cmd+K command palette | Met | `⌘K` (also `Usta › Command Palette…`) opens one list over the window: the sessions in the order of the sidebar, the projects and 13 commands with their keys; typing filters by name, project and keywords, Enter goes there, Escape leaves. Looked at under the offscreen driver; `ade-ui/tests/keys.rs` (3 tests). |
| Settings UI | Met | `⌘,` or `Settings` in the sidebar: the permissions a new session starts with, whether Claude Code may use Usta's device tools without asking (off by default), Option as Meta in terminals, the terminal font size (10 to 20), system notifications, and the list of shortcuts. A change applies at once and is written to `settings.json` next to the store 400 ms later and again at quit; a file that cannot be read is reported and left untouched. `ade-core/tests/prefs.rs` (5 tests), `ade-ui/tests/keys.rs` (4 tests, one of them a change made just before quitting), two unit tests of the writer in `ade-ui/src/prefs.rs`. |
| Keyboard-first navigation | Met | `⌃Tab` / `⌃⇧Tab` step through the sessions in the order of the sidebar, `⌘⇧A` goes to the next session that needs the user, `⌘L` puts the cursor into the message box, `⌘J` shows or hides the side panel, `⌘⇧G` Changes, `⌘⇧V` Preview, `⌘⇧H` Home, `⌘O` adds a project, `⌘N` a session, `` ⌃` `` the terminal. `ade-ui/tests/keys.rs` (2 tests). |
| FPS / RAM numbers, fixes for hot spots | Met, with the limits named below | Measured and one hot spot fixed (the table below). |
| E2E tests for the critical flows | Met | `ade-ui/tests/e2e.rs`: an agent that is a shell script in the dock calls the installed `usta-hook` exactly as Claude Code does, so every step crosses the real pieces: PTY, hook script, `curl`, the loopback endpoint, the bus, the window, git and SQLite. Flow 1: the prompt typed into the message box reaches the agent, the agent asks before its edit, `Allow` in the card lets the edit happen, the turn ends `Ready for review`, the file is staged and committed from Changes, and after a restart on the same store the session, its prompt, the answered card and the edit are back with nothing left waiting. Flow 2: `Deny` in the card, the file is never touched and the turn ends `Idle`. |
| Self-hosting: one improvement built with Claude Code inside Usta | Met | Commit `a3ced18` was written by Claude Code running in Usta's dock and committed from Usta's Changes tab. The story, what the run cost and what it showed are below. |

### Frame times and memory

How it was measured: `cargo test -p ade-ui --release --test perf -- --ignored --nocapture --test-threads=1` (`ade-ui/tests/perf.rs`) on an Apple M4 Pro. Each sample is one change of state plus building, laying out and painting one frame of the 1440 × 900 window on GPUI's test platform. It is the CPU time of a frame on the main thread; drawing on the GPU is not in it, so it is the upper bound of the frame rate, not the frame rate on screen. In a release build the measurement fails when 95% of the frames of a scenario take longer than 16.6 ms.

| Scenario | Before: median / p95 | After: median / p95 |
| - | - | - |
| Overview, 12 projects with 48 sessions, one session update a frame | 4.7 / 5.1 ms | 3.7 / 3.9 ms |
| Session with 10 rows, redraw | 1.0 / 1.0 ms | 0.9 / 1.0 ms |
| Session at the timeline limit (1,424 rows kept of 6,300 events, edits in 24 files), one new event a frame | 7.0 / 7.7 ms | 1.3 / 1.5 ms |
| Same session, wheel scrolling 240 px a frame | 6.9 / 7.3 ms | 1.4 / 1.5 ms |
| Same session, redraw with nothing new | 6.7 / 7.5 ms | 1.3 / 1.4 ms |
| A backlog of 6,000 events, 100 a frame | 8.5 / 9.1 ms (0.50 s in all) | 2.0 / 2.2 ms (0.12 s in all) |
| Changes without git, 300 edited files, redraw | 24.7 / 26.4 ms | 1.0 / 1.1 ms |
| Changes without git, 300 edited files, wheel scrolling | not measured | 1.0 / 1.1 ms |
| Git review, 40 files with 9,840 diff lines, redraw | 148.9 / 167.3 ms | 2.9 / 3.0 ms |
| Git review, same, wheel scrolling | not measured | 3.1 / 6.4 ms |

The hot spot: the Changes tab built every changed file with all its diff lines on every frame, also while only the chat next to it changed, so the cost of a frame grew with the size of the change (a review of 40 files took 149 ms a frame, about 7 frames a second). The timeline itself was already a virtual list. Fix: the files of Changes are a virtual list too (`ade-ui/src/panel/changes/shelf.rs`), for the git review and for the list without git; only the files in view are built, the hash of a file's diff is computed once per git reading instead of once per frame, and a file is measured again only when its diff, its `Viewed` mark, the split view or an open comment box changes. `ade-ui/tests/changes_list.rs` checks that files out of view are not built and come with scrolling. The second column of the table is the same measurement after the fix. The overview and the 10-row session do not go through the changed code; their two columns differ by what one run differs from the next.

Measured again after agent text became Markdown (the last change of Phase 7; every fifth event of the measured timeline is a message): the session at the limit takes 1.4 / 1.6 ms with one new event a frame, 1.5 / 1.7 ms while scrolling, 1.4 / 1.6 ms for a redraw with nothing new, and the backlog 2.4 / 2.5 ms a frame (0.15 s in all), so a Markdown message costs about 0.1 to 0.4 ms of a frame; the other scenarios are where they were. The measured messages are plain sentences; a message with lists and code blocks was laid out in a test (`a_long_answer_is_fully_laid_out_before_what_follows_it`) but its frame time was not measured apart. Memory then: 68, 75 and 65 MiB.

Memory (resident size of the measuring process at the end of a scenario, release build): 67 MiB with a 10-row session, 72 MiB after 6,300 events, 64 MiB after the review of 40 files. The running release app with the demo feed (three projects, live updates) held 98 MiB over 85 s and used 0.0% CPU as `ps` reports it; that app was a real window, see Known issues.

### Design pass: frame times

Same measurement as above (`cargo test -p ade-ui --release --test perf -- --ignored --nocapture --test-threads=1`, Apple M4 Pro, CPU time of one frame on the test platform), before the pass on `9624fe9` and after it on `fa2b76a`. Logs: `.ade/runtime/screens/design-pass/perf-before.log` and `perf-after.log` (local, not in git). Two scenarios are new: an idle window with one working agent and an idle window without agents, each 120 ticks of 16.7 ms on Home and in an open session, counting the wakeups of the five views and the frames asked for.

| Scenario | Before: median / p95 | After: median / p95 |
| - | - | - |
| Overview, 48 sessions, one update a frame | 3.72 / 4.19 ms | 4.05 / 4.19 ms |
| Session with 10 rows, redraw | 0.98 / 1.04 ms | 1.01 / 1.06 ms |
| Timeline at the limit, one new event a frame | 1.44 / 1.57 ms | 1.60 / 1.76 ms |
| Same, wheel scrolling | 1.57 / 1.79 ms | 1.75 / 1.93 ms |
| Same, redraw with nothing new | 1.40 / 1.75 ms | 1.55 / 1.66 ms |
| Backlog of 6,000 events, 100 a frame | 2.58 / 2.90 ms (158 ms in all) | 2.93 / 3.07 ms (175 ms in all) |
| Changes without git, 300 files, redraw | 0.92 / 1.22 ms | 1.02 / 1.38 ms |
| Changes without git, 300 files, scrolling | 0.99 / 1.05 ms | 1.13 / 1.20 ms |
| Git review, 40 files, redraw | 2.87 / 3.33 ms | 2.96 / 3.01 ms |
| Git review, 40 files, scrolling | 2.98 / 6.37 ms | 3.02 / 6.36 ms |
| Idle Home, no agent working | 0.17 / 0.19 ms; 0 wakeups, 0 frames | 0.18 / 0.19 ms; 0 wakeups, 0 frames |
| Idle session, no agent working | 0.29 / 0.31 ms; 0 wakeups, 0 frames | 0.28 / 0.29 ms; 0 wakeups, 0 frames |
| Idle Home, one agent working | 0.17 / 0.35 ms; 48 wakeups in 2 s | 0.18 / 0.36 ms; 48 wakeups in 2 s |
| Idle session, one agent working | 0.30 / 0.93 ms; 96 wakeups in 2 s | 0.31 / 0.92 ms; 96 wakeups in 2 s |

No scenario grows by more than 0.4 ms, and none asks for a frame when nothing moves; a working agent wakes only the views that show its breathing mark, 24 times a second each, as the pulse did before. A first run after slice 5 grew more: the backlog to 4.63 / 5.44 ms, the review while scrolling to 3.88 / 8.46 ms and the overview to 4.55 / 5.82 ms. Causes and fixes (`fa2b76a`): every row of a burst counted as new and slid in, and the set of new rows was swept on every arrival (now rows slide in only when they arrive one by one, 120 ms or more apart); every visible timeline row, sidebar group and Home card ran a `transition` on every frame (now a fold or a hover fade is computed from the time it started, and a row at rest costs one lookup); every visible diff line was lexed again on every frame (now a line's colours are kept in a bounded cache, 4,096 lines, keyed by language, sign and text). Memory at the end of the scenarios: 69 MiB with 10 rows, 77 MiB after 6,300 events, 66 MiB after the review (before: 66, 73, 64 MiB). `cargo clean --release` after each run gave back 2.0 GiB.

### Living look: frame times

Same measurement, on the `beta` branch with the embers drawn on one canvas each. Log: `.ade/runtime/screens/design-pass/perf-living.log` (local); the overview and idle rows are from a second run after the embers moved from eight divs to one canvas.

| Scenario | After the design pass (`fa2b76a`) | Living look |
| - | - | - |
| Overview, 48 sessions, one update a frame | 4.05 / 4.19 ms | 4.96 / 6.03 ms |
| Timeline at the limit, one new event a frame | 1.60 / 1.76 ms | 1.91 / 2.37 ms |
| Git review, 40 files, redraw | 2.96 / 3.01 ms | 3.19 / 3.78 ms |
| Idle Home, no agent working | 0.18 / 0.19 ms; 0 wakeups, 0 frames | 0.29 / 0.29 ms; 0 wakeups, 0 frames |
| Idle session, no agent working | 0.28 / 0.29 ms; 0 wakeups, 0 frames | 0.37 / 0.39 ms; 0 wakeups, 0 frames |
| Idle Home, one agent working | 0.18 / 0.36 ms; 48 wakeups in 2 s | 0.32 / 0.67 ms; 50 wakeups in 2 s |
| Idle session, one agent working | 0.31 / 0.92 ms; 96 wakeups in 2 s | 0.40 / 0.82 ms; 50 wakeups in 2 s |

The overview grows by 0.9 ms, inside the 1 ms allowance: it draws 96 marks of seven dots each, and the background behind it. The first version of the embers, eight divs a mark, cost 6.15 ms there and was replaced by one canvas a mark. The background costs about 0.1 ms a frame when it stands still. The shared clock halves the wakeups of a session with a working agent (96 → 50 in 2 s): the embers, the shimmer and the background step together instead of at their own phases. Without a working agent the window still asks for no frames, and a mouse over the background wakes it only until 0.6 s after the mouse stops.

### The look «Лист», the reader and the drawings: frame times

Same measurement, Apple M4 Pro, release, on 2026-12-23: `9d76200` (the last commit before this work) and the state after it, in turn, with `.ade/runtime/top-tier/measure.sh` (local). Three rounds on a quiet machine (load 4 to 2.9), after is `313ab71`.

| Scenario | Before: median / p95 | After: median / p95 |
| - | - | - |
| Home, 48 sessions, one update a frame | 18.07 / 18.80 ms | 5.40 / 5.48 ms |
| Same, every row built because a screen reader or another helper listens | 18.20 / 19.22 ms | 10.80 / 11.08 ms |
| Session with 10 rows, redraw | 1.31 / 1.71 ms | 1.28 / 1.31 ms |
| Backlog of 6,000 events, 100 a frame | 3.68 / 3.94 ms (219 ms in all) | 3.80 / 7.68 ms (282 ms in all) |
| Timeline at the limit, one new event a frame | 1.94 / 2.28 ms | 2.28 / 3.12 ms |
| Same, wheel scrolling | 2.16 / 2.34 ms | 1.78 / 1.94 ms |
| Same, redraw with nothing new | 1.91 / 1.94 ms | 1.88 / 1.92 ms |
| Changes without git, 300 files, redraw | 1.63 / 1.65 ms | 1.62 / 1.68 ms |
| Changes without git, 300 files, scrolling | 1.82 / 1.95 ms | 1.53 / 1.64 ms |
| Git review, 40 files, redraw | 2.91 / 2.99 ms | 2.94 / 3.07 ms |
| Git review, 40 files, scrolling | 3.08 / 5.37 ms | 2.91 / 5.16 ms |
| A tick of a working agent beside an open diff of 40 files | 1.48 / 1.50 ms | 0.27 / 0.28 ms |
| Same, without the panel | 0.41 / 0.42 ms | 0.30 / 0.31 ms |
| Idle Home, no agent working | 0.40 / 0.41 ms; 0 wakeups, 0 frames | 0.35 / 0.36 ms; 0 wakeups, 0 frames |
| Idle session, no agent working | 0.48 / 0.49 ms; 0 wakeups, 0 frames | 0.46 / 0.47 ms; 0 wakeups, 0 frames |
| Idle Home, one agent working | 0.41 / 0.82 ms; 50 wakeups, 0 frames | 0.37 / 0.74 ms; 50 wakeups, 0 frames |
| Idle session, one agent working | 0.51 / 1.04 ms; 50 wakeups, 0 frames | 0.50 / 0.91 ms; 50 wakeups, 0 frames |

The first run had two places that got slower: one new event a frame at 2.28 / 3.12 ms instead of 1.94 / 2.28 ms, and a backlog of 282 ms instead of 219. A profile put it on one thing, the arrival of a message: it was laid out with its first word, the rest was appended, the kit read the appended text in the background and the window was drawn once more for each message. Now the whole message is laid out in its first frame, only the last one still fades in, and at most three plain rows open at once (`4ed071c`, `tests/arriving.rs`).

The timeline again on `e2c95a1`, seven rounds in turn. The machine was not quiet (load 10 to 25), so only the two columns compare with each other, not with the table above:

| Scenario | Before: median / p95 | After: median / p95 |
| - | - | - |
| Session with 10 rows, redraw | 1.58 / 2.01 ms | 1.58 / 2.05 ms |
| Backlog of 6,000 events, 100 a frame | 5.58 / 6.45 ms (352 ms in all) | 5.06 / 5.64 ms (302 ms in all) |
| Timeline at the limit, one new event a frame | 2.81 / 3.58 ms | 2.68 / 3.36 ms |
| Same, ten events a second on a clock that goes | 2.85 / 3.71 ms | 3.02 / 3.72 ms |
| Same, wheel scrolling | 3.11 / 3.67 ms | 2.55 / 2.88 ms |
| Same, redraw with nothing new | 2.69 / 2.99 ms | 2.51 / 2.89 ms |

With one event a frame the clock of the test stands still, so every row counts as arriving at the same moment and none opens; the row with ten events a second was added because of that.

What stays: at ten events a second a frame with a new row costs about 0.17 ms more at the median and the same at p95. That is the row that opens and the words that fade in. With Reduce motion the chat is 4 to 9 % faster than before.

### First day, part 2: frame times (2026-12-24)

In turns on a quiet Mac, load 2 to 4: `798ee1d` (before all of it, twice), `1712027` (part 1, three times) and `c184091` (part 2, three times). Medians in ms, before → part 1 → part 2: overview with 48 sessions 5.30 → 5.46 → 5.36, under accessibility 10.40 → 10.76 → 10.77; the chat with one new event a frame 1.81 → 1.86 → 1.87, scrolling 1.72 → 1.74 → 1.78; review of 40 files 2.87 → 2.80 → 2.90; 300 changed files 1.56 → 1.58 → 1.61; an idle window 0.34 → 0.34 → 0.35. So the frame costs one to four percent more than at the start, at most 0.4 ms of 16.6. New: the tree with 50,000 commits scrolls in 2.04 (p95 2.14) and jumps in 2.12, fifteen agents at work take 2.59 (p95 3.46), their replay 1.21. A window at rest is woken 0 times. 50,000 commits take 25 MiB, a long session 52 instead of 50 MiB.

On `c184091` all checks passed: fmt, clippy twice, 2,666 tests of the workspace, 0 failed, 26 ignored (real devices, live runs, measurements), `--smoke`. One live pass with the real `claude` on that build: a new project, a question, a repair, a commit by two keys.

### First day, part 1: frame times (2026-12-23)

Old (`798ee1d`) and new (`1712027`) in turns, three times each, on a quiet Mac (`tests/perf`, without the real simulator and emulator). Median of the three medians, in ms: overview with 48 sessions 6.07 and 6.11, under accessibility 12.92 and 12.44; the chat with one new event a frame 2.09 and 2.16, scrolling 1.86 and 1.96; review of 40 files 3.43 and 3.19; an idle window 0.38 and 0.36. No scenario moved by more than the spread between two runs of the same version. A window at rest is woken 0 times, one with a working agent 50 times in 2 s, as before. Memory after 6,300 events 49 and 50 MiB.

### The improvement built inside Usta

The task came from the end-to-end tests: the bridge records the absolute path Claude Code reports for an edit, so the Changes tab of a folder without git listed files as `/Users/…/project/src/a.rs`.

How it was done, on 2026-12-20:

1. A git worktree of this repository on the branch `selfhost/relative-paths`, in an ignored folder inside the repository, so Claude Code already trusted the place and asked nothing.
2. A scratch Usta on its own store, started offscreen (`--data <scratch store> <worktree>`), which added the worktree as a project and installed its hooks into the worktree's `.claude/settings.local.json`.
3. `⌘N`, New session. The form offered `Accept edits` because the scratch `settings.json` named it as the default, so the new Settings were part of the run. Usta started the real `claude` 2.1.353 (Haiku 5.5) with `--permission-mode acceptEdits` and its MCP server.
4. The prompt went through the message box, as a user's would. The agent read two files and made six edits (+73 −8) in about 20 seconds: `display_path` in `ade-ui/src/panel/outputs.rs`, its use for the list of edited files, and five unit tests. It ran no shell command and no permission card came up.
5. Usta showed `Ready for review` and `Changes 2`. `⌘⇧G`, both files staged, a message typed, `Commit`. That commit was cherry-picked to `main` as `a3ced18`. The worktree and its branch are removed.

Cost of the run, from the session's transcript: four assistant messages, 8 input and 4,219 output tokens, 71,740 tokens written to the prompt cache and 308,254 read from it. A screenshot of the review is kept outside the repository (see `## Итог`).

What the run showed, and what was done about it:

| Seen in the run | Done |
| - | - |
| The user's message appeared in the chat and in the session title wrapped in `<pasted_content id="…">` lines: the message box sends text as a paste, and Claude Code marks a long paste that way in the prompt it reports. | Fixed: the bridge drops a matching pair of those lines before it records a prompt (`ade-bridge/src/paste.rs`, 6 unit tests and `ade-bridge/tests/prompts.rs` through the real endpoint). A line without its pair is the user's own text and stays, and pasted code keeps its indentation and its line ends. |
| The agent's message showed Markdown as typed: backticks, `**`, list dashes. | Fixed: agent text is drawn by the kit's Markdown view (`ade-ui/src/session/said.rs`); the one-line summaries used for a session's activity drop the same marks (`said_line` in `ade-bridge/src/describe.rs`, 5 unit tests; code inside a fence and arithmetic are left as written). A link in agent text is a link only when it is `http` or `https` and shows its address while the pointer is over it, anything else is drawn as plain text, HTML in agent text is shown as the text it is, and a picture named in agent text is never loaded (`ade-ui/tests/said.rs`, 4 tests; the link test and the HTML test each fail without their rule). The demo feed now carries a message with a list, code and bold. |
| After the turn Claude Code showed its own dialog in the terminal (a plugin recommendation). Usta has no hook for such a dialog. | Not fixed, see Known issues. |
| This repository's checked-in `.claude/settings.json` allows `cargo` and `git` commands, so an agent here runs them without a card. | Nothing to fix in Usta: the card follows Claude Code's own rules. Named in Known issues. |

Not measured: frames as the display shows them (that needs the real window in front and a frame counter, and the checks here never take the user's screen), and memory with live terminals and device frames over hours.

## Phase 0 checklist

| Criterion | State | Evidence |
| - | - | - |
| Environment audit | Done | `.ade/env-report.md` |
| Rust ≥ 1.88 | Done | `rustc 1.100.1`, installed by the user with rustup on 2026-12-19; real floor is 1.100 (`docs/DEPENDENCIES.md`) |
| GPUI Kit skills installed | Done | `.claude/skills/gpui-kit`, `.claude/skills/gpui-kit-design-guides`, `skills-lock.json` |
| Guides cached | Done | `.ade/docs/coding-guides.md`, `design-guides.md`, `getting-started.md`, plus `installation.md`, `webview.md`, `llms.txt` |
| Guides read before UI code | Done | Coding Guides, Design Guides, Getting Started and the `gpui-kit` skill read in full before any UI code |
| Crate versions resolved | Done | `docs/DEPENDENCIES.md`; re-checked with `cargo info`, workspace resolves and builds |

## Decisions

- 2026-12-24. **Files of a message are a thing of their own** (`session/shelf`, `ade_core::enclosed`). They travel as lines of mentions under the words, always in quotes, `@"/a b.png"` (a bare `@types/node` is somebody's word, never a file), in a goal on its line, and are found again in the prompt the hooks report, so the store, the queue, drafts and ↑ needed no new field.
  - Checked against the real Claude Code 2.1.358: `@"path with spaces"` at the end attaches the picture itself, and `@"cart.js"` the file of the folder (Haiku answered from both with the Read tool off). **A message that ends in a mention is not sent by the Enter after the paste**: the list of files opens and takes it. `Cockpit::paste` therefore adds one space after such a message.
  - A title, Home's line and the queue call a message of files alone by their names (`enclosed::told`).
  - **Pictures without a file** (Photos, browsers, messengers): `carried/native.rs` puts its own answers in front of three methods of GPUI's window class (`draggingEntered:`, `draggingUpdated:`, `performDragOperation:`) and registers the types of promises and pictures. It offers GPUI a folder of its own as the dragged path, so every drop target works as with a file; the chat claims the folder (`carried::claim`) and gets what comes. First the promise (`NSFilePromiseReceiver`), then, when none comes in 14 s, the picture on the pasteboard. Without the methods (another GPUI) only files can be dropped, and the log says so.
  - They lie in `<data folder>/dropped/<id>/` and go after 30 days; an older message then says "Not there any more".
  - HEIC, AVIF, TIFF and BMP are turned into JPEG or PNG by `sips` into that folder, because Claude reads only PNG, JPEG, GIF and WebP; a file with a quote or a line break in its path gets a link with a plain name there. What cannot be turned within a minute is not passed on: the tile says "Claude can't read it". The original is never touched. Previews of films and documents come from `qlmanage`.
  - A script can drag: `carry <x> <y> <file|file>`, `carry drop`, `carry away`, and `carry gift <x> <y> <pasteboard type> <file>`, which goes through the native methods of the window.
- 2026-12-24. **A file drag is the pointer.** gpui 0.3.0 leaves `last_input_modality` alone on `FileDropEvent`, and `Hitbox::is_hovered` is false while the last input was a key: a file dropped after typing found nothing under it. `carried::wakes_the_pointer` at the root of `Shell` answers the first move of such a drag with a real mouse move, so every drop target and its highlight work. gpui-fast 0.1.23 has it fixed inside; drop ours when the kit does. Test: `a_file_dropped_after_typing_is_not_lost`.
- 2026-12-24. **No session begins beside an empty terminal.** `Cockpit::panel_tab` answers Changes while the panel stands on Terminal and the opened session has none (`frame.has_no_terminal`), the way it does for Team; the person's own choice of Terminal in that session wins.
- 2026-12-24. **The Terminal tab is the person's, not the agent's.** The owner: beside the chat only a terminal, the session with Claude Code stands there twice. The agent of a chat keeps its PTY in `Terminals`, but its tab is neither laid out nor in front until it is called (`Terminals::laid_out`, `Dock::agent_is_called`). All ways to it go through `Cockpit::lend_the_panel`: beside the chat for a notice, whole for a card and for `Agent terminal` in the palette. It leaves with the next message, with Restore, with another tab and with any move of the panel. A click on Terminal and ``⌃` `` open a shell when there is none; stepping to another session starts no program. Codex and Shell sessions live in the terminal as before. Tests: `tests/own_terminal.rs`.
- 2026-12-23. **One source of truth about Claude Code and the account.** `ade_bridge::readiness` (pure, tested) holds the questions for the login shell and reads the answers, `ade_terminal::ask` runs them, `cockpit/readiness.rs` keeps the state: `readiness()`, `check_readiness(cx)`, `watch_readiness(cx)`, `sign_in(window, cx)`, `install_claude(window, cx)`, `take_step(step, window, cx)`.
  - The lowest version is 2.1.152, the first with the hook `MessageDisplay`: before it nothing the agent says reaches the chat. `background_tasks` came with 2.1.145, `StopFailure` with 2.1.78, unknown hooks stopped breaking a settings file with 2.1.101 (Claude Code's changelog).
  - `claude auth status` is asked only from 2.1.317 on. Until then it could end in the middle of a token refresh and sign the person out at the next start (changelog of 2.1.301 and 2.1.317). An older version is "Account not checked" and blocks nobody.
  - Claude Code that the shell does not see is used where it is (`~/.local/bin` and the other known places, `readiness/places.rs`): the official installer puts it there and a new Mac has no such folder on its `PATH`, so everybody who installs from Usta would otherwise be stuck. Agents start with `exec ~/.local/bin/claude …`. An alias or a function named `claude` does not count, because `exec` does not take it.
  - `claude auth status` says "signed out" to a person with a gateway token (`ANTHROPIC_AUTH_TOKEN`), checked with a made-up token in an empty config folder. The question therefore also asks whether that name is set in the shell or in the user settings; the value never leaves the shell.
  - What is missing is asked for every 3 s, after five minutes every 15 s, after thirty not at all, never more than a quarter of the time the shell takes, and only while the first screen, New session or a step waits for it in a window that can be seen. When everything is there nothing is asked, except once when New session opens and on coming back to the window after ten minutes.
  - macOS checks a program at its first start, which took over 10 s for a new script under load here. A question without an answer is asked again with twice the patience, up to 60 s, and the screen says who is slow: the shell or Claude Code.
- 2026-12-23. **The first session starts when the folder is chosen,** not with the first message. Claude Code needs seconds to start and may ask its own first questions (its colours, trust in the folder); both would otherwise come after Enter. A started session costs nothing until something is sent. The panel stays on Terminal for the same reason.
- 2026-12-23. **What three newcomers stumbled over** (first walks without a word of explanation, a stand-in Claude Code).
  - The first tasks have a place that comes from the height of the window alone: both who took one hit the row below, because a notice had moved them.
  - A fresh layout (`Layout::fresh`, no `layout.json` yet) hides the side panel and lets it wait (`panel_waits`) for the first file an agent changes: a finished `FileEdit`, or files that git counts anew while the shown agent works. It comes by itself only where it folds nothing (from 1184 px with the usual widths); in a narrower window the sidebar would go and the chat would shrink to 440 px in the middle of an answer.
  - Six more strangers on the repaired way got their answer with 5 to 7 clicks and 2 keys. What they still said is in too: the lent terminal leaves with the first message, not by itself; nothing lights up under a resting pointer; the start has the moving mark. Not done: a chat that says why the mode is Default when the account has no Auto. The row exists only after a switch by hand (`Live::absorb`); at the start it would be one more red row in every recording.
  - Usta looks into `.claude.json` 40 ms to 1.3 s after a key in the terminal of a question, not only every 3 s, and believes "nothing is asked" only when it read it twice, because the file may be caught half written. When a question is answered the start counts anew, so no "has not answered yet" flashes up.
  - "Push…" without a server rests until HEAD is not the one Usta saw first; whether a commit from before was ever published cannot be known without a server.
  - The kit shows a tooltip when a button appears under a resting pointer. `hints.rs` keeps its delay at a day and sets the usual half second only while a move of the pointer is handled.
- 2026-12-23. **The demo is a second Usta** (`open -n Usta.app --args --demo`, or the program itself outside a bundle): it has no store, no hooks and no settings, so it cannot touch the person's.
- 2026-12-23. **What stands in the way outside the chat is a `Fault`** (`ade-ui/src/fault`): a name, a headline, one sentence, one main `Mend`, at most one other, the raw words. The cause is found in the crate that knows it: `ade_project::look` (a folder), `ade_git::snag` (git), `StoreError::trouble` (the history), `ade_project::why_it_ended` (a server), `ade_devices::lacks_for_*` (devices). Both use the words, parts and rules of the notice in the chat.
  - A project that moved keeps its id. `Cockpit::rehouse` gives it and its sessions the new folder. Its worktrees stay where they are: the pool of the new place is a link to the old one and `git worktree repair` joins them, so their sessions keep their folder. A pool goes along only if the repository itself names each worktree in `.git/worktrees/*/gitdir`; before that rule a foreign repository with a `slot-1` got the worktrees of this project. A folder is the same project only if it is the very folder Usta saw before (its device and inode, kept in memory). Everything else, also a folder with the hooks of Usta in it, is asked about: copies and worktrees have them too. The menu of a project has Change folder…, which is also the way back. Whether Claude Code resumes a conversation whose project folder has another path was not tried (no live runs here).
  - A push that is behind is repaired with fetch and merge, never with a rebase or a force. On a conflict the merge is taken back and the agent gets a draft. Nothing is sent to an agent by Usta. **A merge of Usta throws nothing away that somebody else did** (`ade-git/src/{foresight,join,quiet,undo,hidden}.rs`). `git merge-tree` tells the result first, so a conflict touches no file. Only a clean merge runs, because the checks of the project need it in the folder. If one refuses or hangs (ten minutes), Usta takes the merge back only with proof: HEAD has not moved, `MERGE_HEAD` is ours, the index is exactly the tree that `merge-tree` told, no file the merge removed is there again. It does so with a two-tree `read-tree`, which keeps what is not from the merge and refuses as a whole where something overlaps; `merge --abort` and `reset --merge` both deleted what an agent had staged meanwhile. Without proof the merge stays, as a whole merge that can be finished, and Usta says so; if only a part of it is left, Usta writes no `MERGE_HEAD` and says that instead. **Usta never moves a branch back.** Once the merge is in the branch it stays there, whatever somebody did while a `post-merge` hook still ran: a step back could have moved his branch or dropped his commit. Usta then says that the merge is made and that somebody went on (`GitError::WentOn`), and a push does not go on by itself. When somebody moves HEAD, begins his own merge or takes the files of the server back while a check runs, Usta stops its own at once (that the merge had come at all is told by git's own `AUTO_MERGE`, not by the luck of a look): git itself writes its `MERGE_HEAD` over his when the check refuses. A file git ignores is never overwritten: `merge` does that without a word, also with `--no-overwrite-ignore`.
  - `Set up git` runs `git init` and writes nothing into the project: secrets are always left out through `.git/info/exclude`, build output only when the project has no `.gitignore`. The first commit is the person's.
  - A damaged or newer history is renamed with its day, never deleted. The new one is written whole beside it first (`Store::renew`), the old one gets its second name by a hard link, and a note beside the file says that name until it was told, so neither a full disk nor a kill leaves an empty Usta without a word. While Usta runs, the `Store` changes its file under its own lock: whoever holds it goes on, and SQLite cannot delete the log of the new file by its name. What can still be read of its projects goes into the new one. Sessions do not: they stay in the old file.
  - **A pipe of Usta may end up in somebody else's child.** On macOS a pipe is made first and marked close-on-exec a moment later. A shell that starts in that moment takes it along and keeps it open for hours, so whoever reads it to its end waits as long. Two answers. What lives long starts without anything above descriptor 2 (`ade_core::starts_alone` around `alacritty_terminal`, by a fork handler that acts only for the thread that starts a terminal; `takes_nothing_along` for the emulator, Chrome and the kept helpers). Who reads a finished child uses `ade_core::output_of` or `ChildOutput`: it stops when the pipe is empty and a second has passed, never by the clock alone, so no output is cut. New code does not call `Command::output()` in the app.
  - The bridge tries again every 5 s like the history does. Both write into the same folder, so both failed on a full disk, and only one of them would have come back.
  - Run in Preview approves exactly the command that stands beside it, nothing else; as soon as the project's own file brings any command, only the project page approves.
  - A cause is named only when it is known. A push over two minutes may be an upload or a hook, `xcrun` may fail for other reasons than a wrong path, a stale network disk is not a deleted folder, and a command that was not found may be a package or a program. Then the words say so.
  - Each project folder is looked at on its own, with four seconds of patience; a network disk that hangs is asked once and holds up nobody.
  - A second Usta still shows its small window. Bringing the first one to the front cannot be checked without a real window, and if macOS refused, the second one would vanish without a word.
- 2026-12-23. **One gate for every keystroke of Usta** (review of part 1, K1). An Enter into a permission that only the terminal shows would approve it, and Shift-Tab in a file permission allows it for the rest of the session. `send_block_for` therefore knows a fourth reason, `Asks`: a hook told of a question without a card, the screen ends in a choice, or a message lies unanswered and nobody has looked. Messages, commands, model, effort, Compact, Goal, Continue and the mode picker all pass it; only Stop does not, it is the person's own Escape.
  - Reading the screen is an exception to "Usta observes through hooks": its last four lines, right before typing and while a question that a hook told of is open, and never to draw a conclusion about the agent's work.
  - A start failed when Claude Code was never heard since the launch, however long it took. "Folder not trusted" needs the question or its answer on the screen, "Conversation is gone" the words of Claude Code; then Start again leaves `--resume` out.
  - "You are signed in" needs proof: the sign-in ended with code 0, the account changed from signed out to signed in, or Claude Code reported `auth_success`.
  - Who is signed in by a company gateway may look signed out. Usta reads the managed and the project's settings for `ANTHROPIC_AUTH_TOKEN` (never its value), "Go on anyway" passes the first screen, and in a chat Send now sends.

- 2026-12-23. **What went wrong with an agent is a typed trouble** (`ade_core::Trouble` on `TaskSession`, store version 8). The bridge names the cause of a `StopFailure` from its code and its words (`ade-bridge/src/trouble.rs`), the window names how a process ended (`cockpit/exits.rs`). The engine knows the turn, the window knows the process: `engine/trouble.rs::known_to_both` decides who is right. A turn's trouble ends with the next good event; `is_over` says that the cause has passed while the cut turn still waits for Continue.
  - Continue is the person's own click and sends the word "continue". Usta sends nothing by itself, also after a reset. Claude Code documents that it goes on by itself after a plan limit (interactive mode page, "Wait for a usage limit to reset"), but not when the setting is off, after Esc or after three times, and no hook tells which. So the chat promises nothing; when it does go on, its next event takes the notice away.
  - Before its reset a limit of the plan is not "needs you": `TaskSession::waits_for_time` is the one rule for the sign, the lists, the counter and the notices. The reset itself is one timer in the cockpit.
  - After a new sign-in the agent runs again with `--resume` before it goes on. Whether a running Claude Code picks up a sign-in made elsewhere was not proven.
  - Usta reads `.claude.json` for two facts, whether Claude Code was set up and whether the folder is trusted, only while an agent starts, and never writes it.
  - Unsent words live in the table `unsent`, written 0.4 s after the last key and at quit. They come back held by the session they were written for; a queue goes only once its agent runs again.
  - A Claude Code session no longer opens the Terminal panel, new or resumed, and the keyboard is in the message box.
  - A turn that was open when Usta closed is Failed with "Usta closed while it worked", never Done.
- 2026-12-23. **The harness is measured.** `docs/HARNESS.md` says how it is built, what every change brought and what was taken back; `crates/ade-bench` runs ten small tasks with a hidden check. The rule from now on: a change of the instructions, the agents, the hooks or the checks stays only with a line in that document.
  - **The lead hands over early.** It used to solve the task on Opus and dictate the solution to a worker, who then read everything again. Now it looks only until it knows the files, the document that says what is right and the command that proves it, and gives all of it to one worker on Sonnet. The rule of the owner, that the main agent of an orchestrating session changes no code itself, stands. `team_by_size` in the settings file is the other way of leading, off by default: small changes by the lead itself. It is kept as the value 2 of `sessions.orchestrates`, so no migration was needed.
  - **Points to go back to live in a git folder of their own,** `.git/usta/checkpoints`, not among the refs of the repository: `git log --all`, `push --mirror`, `gc` and the stash of the person never meet them. Which files count is asked of the person's own git, bytes are stored raw (no filters, no line endings), objects that only a stash or nothing holds are copied, and going back lays all files out aside before the first one moves. What a point did not know stays as it is.
  - **A proof claims only what is known.** A check counts when it started after the last possible change and its own result is the exit code of the command; everything else is listed as not proven.
  - **A waiting hook watches Usta, not the other way round.** The script asks `/alive` every ten seconds. Signs of life inside the answer were tried first: `curl` counts one byte in ten seconds as silence and dropped the card after 36 seconds.
- 2026-12-23. **Tools speak like a person.** From the first full live run on two phones (`fixes-4.md`, points 1, 3 and 4). `ade_core::deeds` is the one table of words: 24 tools of Usta in three tenses, a few of Claude's own, and rules for the names of servers, devices and apps; `ade-mcp/tests/words.rs` walks the catalog, so a new tool without words fails. The bridge asks the toolbox for the names before a call (`Tools::names`), so the words are known while the tool still runs; typed text is never part of them.
  - A device call used to count twice, as a tool call and as a device step. Once a session tells its calls, its steps go only to Verification (`Timeline::device_steps`), also in sessions stored before. `ToolSearch` is not told at all.
  - The Preview follows the acts the toolbox announces, 2 s after the last act of the same agent on the device that is shown, 30 s after the last act of another one. Both are in `cockpit/whereabouts.rs`, without GPUI.
  - `--demo --scene phones` plays it: one agent, two phones.
- 2026-12-22. **One tick for the window.** Marks, the thinking line and the background each had a timer of their own; now all of them move on one step of 40 ms (`pulse.rs`). In two seconds the window draws 50 frames with one working agent and with ten, on Home, in a session and with the sidebar hidden, and none when nobody works or under Reduce motion (`tests/one_tick.rs`).
- 2026-12-22. **The mark is an eagle.** The owner chose the head of a berkut over an anvil made of lines of code and the Kazakh letter Ұ, and turned down a flying one: the falconer sends the bird out and it comes back with the catch, as a person sends an agent. Three animations stand for three kinds of work, `Toil::{Reads, Writes, Thinks}`; `Toil::of` reads the first word of the activity that `ade-bridge/src/describe.rs` writes, so nothing new is stored. The mark is one canvas of paths under content masks (`ade-ui/src/berkut`), without a clip or a picture. It takes the place of the embers of 2026-12-20.
- 2026-12-23. **The eagle has feathers and a longer beak.** The owner found the first head too round and picked this one of twelve: a flat brow with a step over the beak, a hooked beak, five feathers swept back, a narrow eye. The outline is data now (`berkut/shape.rs`: `Step::{Line, Tip, Curve}`), so the feathers, the dots of a thought and the width of a written line all come from the same points. Reads, writes and thinks are drawn anew; `berkut(extent, ink, mood)` and the common tick stay as they were.
- 2026-12-22. **Drawings in the chat.** `ade-draw` is a crate of its own without GPUI: the model, the arguments of the three tools, the Mermaid readers, the SVG cleaning, the layout, the charts, and a `Figure` of plain marks that `ade-ui` paints and `ade-draw` writes as SVG. Text is measured through a `Ruler`, so the same layout runs in tests and in the app.
  - Layout: written here. Looked at: `merman-layout-shoal` 0.13.1 (MIT or Apache, no dependencies, 80,000 lines, the best of them: good on flat graphs, but groups come out tall and with needless bends), `graphlay` 0.5.0 (42,000 lines), the dagre ports, `elkrs` (Apache, 0.1.1) and `elk-layout` (EPL, not usable), `flowmaid` (GPL, not usable), `mermaid-rs-renderer` (a renderer with its own look). Ours is about 2,000 lines: rows by group, an order found by search over the real drawing, exact coordinates (network simplex), tracks between the rows. `tests/layout.rs` checks 200 random diagrams: no node on another, no line through a node, no label on a node, a line or a label, no line through the name of a group, every arrowhead on its node.
  - A drawing is a trace event of the kind `drawing` with an id derived from the session and the drawing's own id, so the store, the feed and a restart all see one drawing that changes. The store keeps the earliest time of such an event, so it also keeps its place.
  - Permission: `--allowedTools` always names `draw_diagram`, `draw_chart` and `draw_picture`, because drawing changes nothing outside the window. The setting for the device tools still allows all of Usta's tools and is still off by default. The three tools are marked read-only for Claude Code.
  - `draw_chart` reads a CSV file only inside the project folder, after links are resolved, up to 2 MB and 2,000 rows. An SVG is cleaned by an allowlist before it is kept; the renderer never sees the agent's text.
  - Real runs with `claude` 2.1.355 in Usta, a temporary store, Auto, Opus, 3 of the 4 allowed: (1) "Покажи схемой, как устроена Usta" gave 12 nodes and 17 labelled lines after 40 s, right but dense, so the tool now asks for 5 to 9 nodes, labels only where needed and at most three sentences after it. (2) "Нарисуй график" went to `easel`, a chart tool that Claude Code brings itself and draws in the terminal, so the chat showed only text. That call does not reach the hooks, so the server's instructions and the text of `draw_chart` say that the chat does not show charts of other tools. (3) Both questions at once: 10 nodes and a bar chart in 32 s, then four sentences. No card and no trust question came up. After a restart the drawings stood where they were.
  - A node's file is looked for in the project and then up to the root of its repository, never above it.
- 2026-12-22. **The direction is «Лист».** The owner chose it out of three that were drawn as working windows (a flat canvas, the sheet, a console), because the chat reads as a page and nothing competes with the text.
- 2026-12-22. **Black, without a tint.** The owner's words: black, "not dirty". Every grey has equal red, green and blue, because a warm or cold tint over black looks like dirt.
- 2026-12-22. **Flat.** The first direction had raised plates and keys, and the owner turned it down as a look of the nineties. So there are no shadows, bevels, gradients or glows, and the phone is a flat drawing.
- 2026-12-22. **Roles are icons.** The words implementer, reviewer and planner took room and time in every row; the word stays in the tooltip and for the screen reader.
- 2026-12-22. **The window does not explain itself.** The owner asked for fewer texts that say how the app works. What is exact stays exact: loss of work, permissions, secrets, what leaves the Mac.
- 2026-12-22. **The simulator's picture comes through a helper process.** It calls Apple's private frameworks, and a wrong call there throws an exception that ends a Rust process. In the helper that costs a picture, in Usta it would close the window. The helper is Usta's own binary with a flag and takes about 1 % of a core and 10 MB.
- 2026-12-22. **No ScreenCaptureKit.** It needs the Screen Recording permission and a visible window of Simulator; a simulator without a window has nothing to record. The framebuffer needs neither.
- 2026-12-22. **No scrcpy.** It puts a server program on the device, its protocol changes with versions, and for an emulator it gives nothing that the emulator's own gRPC does not. It stays the likely way to a physical phone.
- 2026-12-22. **No Jev and no other paid service.** Jev is a paid API that would get the text of every screen. Usta is open source and the owner wants no paid tools in it. A list of steps from Claude in one turn and saved scenarios without a model do the same work.
- 2026-12-22. **A seam for steps.** A step is plain data, and the board's runner plays steps through `Seat` without knowing who wrote them: a recorded scenario, a list from the agent, or one day a small model on this Mac. Another author needs no change in the runner.
- 2026-12-22. **One registry of devices.** Two sessions on one phone had two locks and two holds, so taking over in one did not stop the agent of the other, and the first to leave shut the phone down for both. `toolbox/registry.rs` now gives out one device and one live screen per device, counts its users, and only the last one gives it back.
- 2026-12-22. **A cached column observes everything it draws.** `Sidebar` and `SessionView` are drawn through `Entity::cached`, so a model they read without observing would freeze on the screen. They observe the cockpit, the terminals and their input fields (a caret blinks through the field's own notify); the ages in the sidebar have a 20 s clock, a working session under Reduce motion a 1 s one. New state in either column needs the same. `tests/cached_columns.rs` draws through the platform and compares with a full redraw, because the kit's `render_frame` ignores caches.
- 2026-12-22. **A finger that leaves the picture is lifted at the edge, not cancelled**, as in Simulator, so a fast swipe over the edge keeps its inertia. It is cancelled when the window loses focus, when the screen is hidden and when it closes.
- 2026-12-22. **The window draws at full pace behind another app** (`inactive_frame_interval: None`), so a live screen does not drop to 30 frames. Nothing else in the window repeats faster than every 40 ms.
- 2026-12-22. **New sessions orchestrate on the latest Opus with High effort.** The owner's wish. `Choices` (agent, mode, model, effort, orchestrates) comes from the settings and is what every way of starting a session passes on; `terminals/claude.rs` turns the session into the launch line. `--model`, `--effort` and the orchestrator prompt (`terminals/orchestrator.txt`) are passed again on Resume, Start again and in a Claude Code tab, because Claude Code restores none of them reliably. "Orchestrates" holds in two places: the prompt, and `ade-bridge/src/orchestrator_guard.rs`, a `PreToolUse` verdict that refuses the main agent's Edit / Write / MultiEdit / NotebookEdit outside Markdown and shell commands that plainly write code. A payload with an `agent_id` comes from a subagent and passes. The guard prefers a miss to a false refusal: a command it cannot read passes. The hook set changed, so installed ones are `Outdated` and rewritten; its guards wait at most 10 s for Usta, and an unreachable Usta blocks nothing.
- 2026-12-22. **The latest Opus on a CLI whose alias is behind.** Before 2.1.354 `opus` and `sonnet` mean 5.5, so Usta asks the login shell for `claude --version` at start and, below that version or while the answer is not in yet, gives Claude tabs `ANTHROPIC_DEFAULT_OPUS_MODEL` and `ANTHROPIC_DEFAULT_SONNET_MODEL` (`terminals/version.rs`). A variable the person already has is left alone, and a newer version follows its own aliases. The table goes when nobody runs an older CLI.
- 2026-12-22. **Schema 6.** Sessions store `effort` and `orchestrates`; older sessions load with no effort and do not orchestrate.
- 2026-12-22. **The engine tells the main agent from its subagents.** `Agent` (`Main` or `Sub(id)`, `ade-bridge/src/agent.rs`) is read once from a hook's `agent_id`, and every ask, running tool, message and row keeps it. What the main agent does (Stop, a prompt, Interrupt) ends only its own cards and commands; `SubagentStop` or a report ends that subagent's; the end of the session ends all. `Crew` (`engine/crew.rs`) knows who works: `SubagentStart` and a launch add, `SubagentStop` and a report remove, and the list in the main agent's `Stop` replaces it, except for a subagent whose card is open. Only `subagent` and `workflow` tasks count. `Turn` (`engine/turn.rs`) says whether the main agent is at rest: with a crew at work the session stays Working ("2 subagents are working"), checks do not run and nothing is announced. When nobody is heard for 15 minutes (by default Claude Code stops a command after 10 at most), or a report does not come within 2, the session rests. `TraceEvent::parent_id` of a subagent's row is the row of its launch when it is known, otherwise an id of its own, so it always groups one subagent's rows. The checklist is the main agent's alone. `TaskSession::waits_for_subagents` lets the composer send at once while only subagents work.
- 2026-12-21. **Design pass 3: nothing outside a row overflows it.** An audit of every row that holds outside text (names, paths, commands, output lines, tool names, models) fixed 16 places: the note and the tool name on command and gate rows, the permission card's title (it wraps), the non-Claude agent label in the composer, the mode button (it may shrink with an ellipsis), the session title at the tightest width, project names on Home cards and rows, file names in Changes, terminal tab names (and the strip, so Maximize stays), the project picker in New session, the checks limits row (it wraps), kit item names, the page title, and slash and `+` rows. Quiet diff figures read 1.2k from a thousand, so the sidebar's slot is never cut. The rule is in `docs/DESIGN.md` → Components, Text in a row.
- 2026-12-21. **Design pass 3: icons for who speaks.** "Claude Code" above a reply, "You" above the person's message and "Question" on a question card were words that repeat on every turn; they are now the agent's resting mark, a quiet person icon and the question mark icon, each with the word in a tooltip. Setup in Preview is a hammer with its command in the tooltip, Run and Stop gained play and stop icons. Actions and states keep their words.
- 2026-12-21. **Design pass 3: keys from other editors.** Added, where an editor already has a key for the same idea: ⌘⇧P and ⌘P for the palette (VS Code, Cursor, Zed), ⌘1 to ⌘9 for the sessions in the sidebar's order (tabs), ⌘⇧] and ⌘⇧[ for next and previous (VS Code), ⌘⇧F to search the sessions, which shows the sidebar first (VS Code, Zed), ⌘R and ⌘. to run and stop the project (Xcode; with no approved command ⌘R opens the project's settings), ⌃⇧` for a new terminal tab (VS Code). None takes a key already bound (⌘⇧M, ⌘⇧I, ⌘⇧E stay Claude Code desktop's), and none is a key a terminal program needs, which is why Run is not Ctrl+R or F5. They live in `shortcuts/ide.rs`, show in the palette and in Settings, and `tests/ide_keys.rs` presses them in a window.
- 2026-12-21. **Design pass 3: the window decides which side columns show.** At 1040 px, the old minimum, a session with the panel had a 456 px column: the header's buttons were pushed out of the window (Hide panel among them) and the thinking line was cut to a word. Now `cockpit::fit` keeps the middle column at least `CENTER_MIN` 440 wide: when the sidebar, the session and the panel do not fit, the column the person opened last stays and the other folds, and it comes back when the window is wide again. The panel wins by default, because it holds the work; a sidebar hidden on purpose (title-bar button or ⌘B, as in VS Code and Zed) stays hidden. The window's width reaches the cockpit through `observe_window_bounds`, the columns' measured widths through the `ResizableState` the shell now owns, so the rule is a pure function with unit tests (`tests/frame.rs`) and a window test (`tests/fold.rs`). With the fold the minimum window goes from 1040 to 880, which fits half of a 1760 px screen. Devices in Preview rest while their panel is folded, as when it is hidden.
- 2026-12-21. **Design pass 3: the panel opens at 440.** The shell owns the columns' `ResizableState` and, the first time the panel is shown, calls the kit's public `ResizableState::resize_panel` with `PANEL_WIDTH` after the frame that measured it, as `docs/DESIGN.md` → Open suggested. The kit gave a panel it had never measured its minimum (320), which wrapped every diff line. A drag after that is kept as it was.
- 2026-12-21. **Design pass 3: one width for the session column's parts.** The composer's measured `Room` now also decides the header and the status line, so they give way together: in a snug column the Checks chip keeps only its dot (its word in a tooltip); in a tight one the header drops the diff stat and drops the word Running (the breathing embers already say it; Needs you and the others stay), and the status line keeps the context bar and its tokens while Context, 5h and Week move into the bar's tooltip.
- 2026-12-21. **Design pass 3: one signal in a sidebar row.** The meta slot is exactly 64 px (was at least 56) and holds the Needs you or failed-checks dot together with the age, or else the diff or the age. Before, a dot and a wide diff sat outside the slot, so titles in one list ended at different places; passing checks also put a green dot on most rows, which said nothing the header and Home do not.
- 2026-12-21. **Design pass 3: diff gutters fit their numbers.** Line-number columns are as wide as the longest number of the file (`code::gutter`, 8 px a digit, two digits at least, plus `S3`), not 40 px each, and the unified view leaves out a column that has no number in the whole file: a new file shows only the new numbers. In the 440 px panel that gives the code 48 to 64 px more before it wraps.
- 2026-12-21. **Design pass 3: a short window starts with the tasks folded.** Under `SHORT_WINDOW` 760 px of height the pinned checklist opens as its one-line header ("Tasks 1 / 4"), so the feed keeps room; a click opens it, and the person's choice wins from then on. Not changed: hover fills on dense rows still change at once, as `docs/DESIGN.md` → Motion decides.
- 2026-12-21. **A message queue while the agent works.** Enter while the session is Working puts the message in Usta's own queue instead of typing it into the terminal, and ⌘Enter (the kit's secondary Enter, Ctrl+Enter off the Mac) sends it at once, as in Cursor, Zed and opencode. The queue lives in the view (`QueueState`), per session, and is not stored, like goals. It empties itself in order from the cockpit observer: a message goes when its session is not Working and `send_block_for` lets it through, and the next waits until the agent has been seen working again, or 3 s, so a command that starts no turn (`/model`) does not hold the queue. Sending needed `Cockpit::send_prompt_to` and `send_block_for`, so a queue can empty into a session that is not the one shown. Goal mode still sends at once.
- 2026-12-21. **The context as a bar with tokens.** The status line's `Context 7%` is now a 64 px bar with `14k / 200k` beside it (`format::tokens`), from the `used_tokens` and `window_tokens` the status line already reports; the percentage moved to its tooltip. The bar turns amber at 70 %, where the Compact chip appears. `TRACK_MIX` moved to `tokens.rs`, because the effort track and the context bar share it.
- 2026-12-21. **Keys for the mode, the model and the effort.** ⌘⇧M, ⌘⇧I and ⌘⇧E, the keys of Claude Code desktop (`docs/research/agent-ide-review.md`). None of them was bound in `shortcuts.rs` or in the terminal's own key context (`terminal/mod.rs` binds only Tab, Shift-Tab and the copy and paste keys), and `tests/keys.rs` still passes. ⌘⇧M steps through the modes the session offers, as Shift-Tab does inside Claude Code, and goes through `switch_mode`, so a locked mode stays locked. ⌘⇧I steps through Fable, Opus, Sonnet, Haiku and sends `/model`; it starts at Fable when the model is not known. ⌘⇧E opens the effort slider, which still sends nothing until a level is chosen. All three wait while the composer's buttons are disabled, and all three are in the command palette and in the Settings list.
- 2026-12-21. **The sidebar and the panel keep their widths.** The kit's resizable row (`gpui-base` 1.0.0, `resizable/mod.rs`) squeezed the sidebar to 216 when the panel appeared: the session column has no size of its own, keeps the width it was stretched to while the panel was hidden, and `shrink_to_container` then scaled every panel that is not fixed. `ResizablePanel::fixed()` is public through the facade (`resizable/panel.rs`, "keep this panel's size when the group's container resizes"; dragging its own handle still resizes it), so the sidebar and the panel are fixed now and the session column alone gives and takes width. The panel still opens at its 320 minimum after it was hidden on the first frame; why, and what the kit would need, is under Open in `docs/DESIGN.md`. Checked in a 1440 × 900 window under Xvfb: the sidebar stays 264 with the panel shown.
- 2026-12-21. **Design system open items closed (design pass 2 audits).** One diff look: the feed's diffs now carry the old and new line numbers read from their `@@` headers (`detail::diff_lines`), and the Changes rows wrap instead of cutting, both with numbers in `size::NUMBER` columns. The segmented track takes the control-line colour (`#2a2a2f`), because the kit draws the selected tab in the canvas, not in `tab_active`; the old `#18181b` track was 1.07:1 against it. The dialog scrim is a theme role at 55 % black: the kit's 20 % on a near-black window left the sidebar and the canvas looking undimmed. A working session's chip says Running without a dot, because its embers already breathe. Add project and Settings use full text like Home and New session. A sidebar session's meta sits in a 56 px slot, so titles end at one place. Segmented tab bars are medium, like the buttons beside them; with the 14 px rem the other tight fits from the audit (the group header, the terminal "+") already fit. The gallery has a table of contents and an id per section. The thinking line and the usage share one line above the composer. Not done: a hover fade on every row; the dense rows of the feed and the panel (steps, options, diff lines, terminal tabs, the command list) still change at once, as `Motion` says, because their render functions have no `Window` for `motion::hover_fill`, and they follow the kit's buttons there.
- 2026-12-21. **One card, one list row, one hairline, one list of stack labels.** `surface::Card` gives every card its padding, radius, hairline and canvas (`card`) or the waiting ring and glow (`waiting_card`); the permission, question, goal, Home and toast cards use it. `surface::list_row` is the sidebar's row with its hover fade, used by the nav rows and the session rows. Every 1 px line is a `border_*_1()` call; `layout::HAIRLINE` stays only for the terminal's painted underline and the composer's divider width. `ade_project::stack_labels()` lists every label the detector writes (the native kinds, the node tables, `Node` and the server table), and the brands test reads it, so a new label without a logo fails that test instead of falling back to the folder. The goal card's border is the hairline now, with "Active" in the accent.
- 2026-12-21. **The composer's state is three small structs.** `session/composer_state.rs` holds `EffortState` (the applied levels, the slider, its focus, open, preview, pointer), `SlashState` (the chosen row, whether the arrows chose it, the text the list was closed for) and `GoalState` (goal mode, the active goals, the clock). `SessionView` keeps one field for each, and `session/mod.rs` went from 392 to 374 lines.
- 2026-12-21. **Tech debt after design pass 2: the composer.** An effort level Usta has not seen opens the slider with no stop chosen: the title says "Not known", the thumb is hidden, and Enter or closing sends nothing; a click, a released drag or an arrow (which starts from Medium) is the person's own choice. A `/clear` typed in the terminal now ends the goal card: Claude Code's `SessionStart` hook carries `source: "clear"` after `/clear` (https://code.claude.com/docs/en/hooks, SessionStart input), the bridge writes the time into `TaskSession::cleared_at` (kept when a stored copy is merged), and a goal remembers the `cleared_at` it was set under, so a newer one ends it. Effort per model follows https://code.claude.com/docs/en/model-config: only Opus 4.6 and Sonnet 4.6 lack `xhigh`, so for a model reported as either of them the slider and the chip have four stops (`slash::Scale`); a stored `xhigh` sits on High there, which is what Claude Code runs. Any other or unknown model keeps all five. The goal card still does not show Achieved or Failed, because the transcript's `goal_status` record is not documented.
- 2026-12-20. **Living look (owner's choices).** Accent: turquoise `#2fd3c1`, picked from screenshots of Usta in turquoise, copper, lime and the old blue; success moved to `#6fcf73` and the code type colour to `#e8d58e` to keep their distance. Agent mark: embers, picked in a browser prototype (`.ade/runtime/screens/concept/index.html`) over a spark and a shanyrak; the prototype's default values were kept (density 0.35, opacity 6 %, pulse 0.7 over about 4 s, mouse radius 150 px, 60 px from the reading column, code tokens). Built so that a resting window stays free: the background pulses only while an agent works, the mouse light fades 0.6 s after the mouse stops, Reduce motion stills all of it. Every repeating animation uses `motion::ticker` (`repeat_synced` with 40 ms steps), so they wake the window together. The work lives on the branch `beta` with the tag `v0.1.0-beta`; `main` stays at the design pass until the owner says to merge.
- 2026-12-20. **Storage hygiene.** Store schema 5: a unique index on `projects.root`; the migration first moves the sessions of a duplicate onto the oldest project with that root and deletes the duplicate. Revert backups are pruned when a new one is written (30 days, 200 at most; files whose names Usta did not write are left alone). Captures of a session untouched for 30 days are removed by the toolbox on its first call after a start, off the main thread; the current session and folders not named by a session id are left alone. Not wired to session removal, because removal lives in `ade-ui`.
- 2026-12-20. **The chat folds the agent's steps.** Every step between two messages of the agent (commands, reads, searches, edits, device actions, tool calls) joins one row, `Work` when the kinds differ: `Edited 2 files, ran 3 commands, read 4 files`, with the running step in its note and each step in the expanded detail. Subagents, cards and messages stay rows of their own. A row holds at most 50 steps, so a long silent run still trims. Changes and Preview read edits and device steps by event, not by row kind.
- 2026-12-20. **Files dropped on the chat** are written into the message box as mentions, like `Attach`; nothing is sent. The message box lights while files are over it.
- 2026-12-20. **Design pass review.** `phase-reviewer` on `9624fe9..3e688c3` against the task and `CLAUDE.md`: no rule broken, four required findings, all fixed in `fa2b76a`. (1) The comment colour fell to 4.2:1 on the tinted diff lines; it is `#9a9aa4` now, at least 5.4:1 on every code surface. (2) Frame times grew by up to 2 ms without an explanation; the causes are fixed and the numbers are under Phase 7 state → Design pass. (3) Kit spacing helpers that fall off the grid were still used for a few widths and insets; they are width tokens now (`tokens::width`), and no `px(..)` literal or numbered kit helper is left in a view. (4) The after screenshots lacked several screens; `after-5/` now has all eighteen of `before/` plus the Home with waiting cards, the thinking line and Markdown code. Taken from its optional findings: chevrons on the 14 px icon scale, more air around waiting cards so their glow is not cut by the list, a smaller halo for the agent mark, Home section labels aligned with the cards. Not taken, see Known issues: hover fades only on sidebar sessions and Home cards, diff lines lexed one by one without the state of a block comment, `MotionReveal` laying an expanded detail out twice, GateFailed and Failed cards on Home without the glow (they wait for a look, not for an answer).
- 2026-12-20. **Design pass: how motion is built.** A fold or hover fade stores the time it started (executor time, so tests drive it with `advance_clock`) and asks for animation frames only while it runs, instead of a kit `transition` called on every row of every frame. Sidebar groups clip to rows × 28 px; expanded timeline details use the kit `MotionReveal`, because their height is not known. Glowing cards get an opaque background: GPUI paints a box shadow under the whole box, so a card without a fill showed the glow through itself. The tab indicator keeps the kit's own motion. The waiting-card glow and the breathing halo are the only shadows in the app.
- 2026-12-20. **Direction change: design pass.** The rule "restraint first: no glow, motion only short fades" is replaced by the new Visual design in `docs/VISION.md`: still dark and uncluttered, but expressive. Spacing, radii, sizes and type come from `crates/ade-ui/src/tokens.rs` on a 4 px grid (the 13 px rem of the kit helpers made every spacing step a non-grid value such as 6.5 or 9.75 px); code and diffs are highlighted by Usta's own small lexer (`crates/ade-ui/src/syntax/`) instead of the kit's tree-sitter or syntect features, which would add C grammars, build time and binary size for a handful of colours; the accent glows only on the focused composer, the primary button, a waiting card and a working agent; motion stays short, honours Reduce motion and never asks for frames when nothing moves. The pass is five commits: tokens, icons, code highlighting, motion and glow, grouping.
- 2026-12-19. **How an agent starts.** A session's agent runs as `$SHELL -l -i -c "exec claude [--permission-mode acceptEdits|plan|auto]"` in the project root, so it sees the same `PATH` and environment as the user's own terminal. Since Phase 3 every mode passes its flag, `Default` as `--permission-mode default`: without it Claude Code starts in the user's own default mode and the picker would lie. Codex is `exec codex`. A plain tab is `$SHELL -l`. The session variables of the Claude Code that launched Usta (a fixed list in `ade-terminal/src/command.rs`) and the alacritty window ids are stripped from the child, so an agent started inside Usta is never mistaken for a nested session. Option acts as Meta; OSC 52 copy is allowed, OSC 52 paste is not.
- 2026-12-19. **Terminals belong to the session, not to the view.** A `Terminals` registry owned by the cockpit keeps every tab's `TerminalView` (and its PTY) alive while the Terminal tab, the panel or the session view is hidden. The agent tab cannot be closed while its program runs; shell tabs can. An ended tab keeps its last screen and offers `Start again`. Extra tabs come from four presets: Shell, Claude Code, Claude Code continuing the last conversation, Codex.
- 2026-12-19. **Session status until the bridge exists.** A started session is `Idle` with the activity `Running in the Terminal tab`; exit code 0 makes it `Done`, any other code `Failed` with the code in the activity. Working / Needs you / Ready come only from hooks in Phase 3; nothing is guessed from the screen.
- 2026-12-19. **The window is its own first writer.** A command (add, move or remove a project, start a session) is applied to the cockpit state at once and published on the bus for the store; the echo is idempotent. A removed project takes its sessions, timelines and terminals with it; files on disk are never touched and the dialog says so.
- 2026-12-19. **Store location and flags.** `~/Library/Application Support/Usta/usta.db` on macOS (XDG data dir elsewhere). `--demo` runs the scripted feed and opens no store; `--data <file>` chooses the file; `--smoke` opens no store unless `--data` is given, so an agent's smoke run never touches the user's data. On start the stored projects and the 48 most recent sessions are published; a session that was still active is restored as `Done` with `Ended when Usta quit`, because its process is gone. Resuming it is Phase 3 (`claude --resume`).
- 2026-12-19. **Which agents are offered.** After the window opens, one background probe asks the login shell for `claude` and `codex`; an agent the shell cannot find is listed as `not installed` and cannot be started. Unknown (probe not finished or failed) does not block anything.
- 2026-12-19. **Shortcuts.** ``ctrl-` `` shows or hides the session terminal, `cmd-n` opens New session, `cmd-c` / `cmd-v` copy and paste inside a terminal, shift+PageUp / PageDown scroll the scrollback, shift+click selects while a program holds the mouse. The maximize button swaps the chat for the terminal; the blank chat of a fresh session offers the same through `Open the terminal`.
- 2026-12-19. **Terminal colours.** ANSI colours are fixed constants in `theme.rs` (`ansi::NORMAL`, `ansi::BRIGHT`): the kit's palette roles are private, and a terminal needs colours that do not move with the accent. Black, white and the default colours come from the theme.
- 2026-12-19. **A shell redraw after a resize can eat a line.** Widening the panel reflows the grid correctly; zsh then redraws its two-line prompt and may overwrite the line above it. Alacritty behaves the same; it is the shell, not the grid.
- 2026-12-19. **Phase 1 review outcome.** Fixed: the open session and pinned sessions are never evicted; the right panel renders from a cache keyed by the timeline's outputs revision instead of re-parsing every diff per frame; a bus lag is logged and shown in the title bar as `N updates missed`; a permission or question card takes one reply and disables its buttons until the echo arrives; trimming a long timeline keeps the reader's scroll position; traces for a session that was never announced are dropped; the `Viewed` set is pruned with its session; the accent is no longer a status colour (Working is neutral and pulses). Deferred with a reason: edits that arrive as raw `Edit` / `Write` tool calls do not reach `Changes` — the bridge in Phase 3 must publish them as file edits with a diff; the empty Home gets its one action with `New session` in Phase 2.
- 2026-12-19. **A session is announced before its events.** `CockpitState` ignores trace events for unknown sessions, so every producer (demo, PTY sessions, the bridge) publishes `BusEvent::Session` first.
- 2026-12-19. **Sidebar groups are exclusive**: a session sits in Pinned, else Working, else its project. Project groups stay listed when empty so the project is always reachable.
- 2026-12-19. **What merges in the timeline**: consecutive reads, edits, searches, device actions and plain tool calls merge into one row; commands, git, subagents, gates and cards never merge. Thinking and usage events are not shown as rows.
- 2026-12-19. **Replies travel on the bus** as `BusEvent::Reply(UserReply)`: permission decision, question answer, permission mode. They are published only from a click. A demo request nobody answers closes as `Cancelled` or `skipped` after its timeout, never as a grant, and the scripted agent carries on without that step.
- 2026-12-19. **`--smoke` draws its own frame when the window is hidden.** macOS gives no frames to an occluded window, and the smoke window must not take focus, so after 2 s without a presented frame the check renders one through the window handle and reports which path it took on stderr. A hang still ends in `SMOKE_TIMEOUT` after 30 s.
- 2026-12-19. **Base size is 13 px and it is the rem**, so the spacing helpers scale with it. Icons are the kit's bundled Lucide at 16 px in rows and 14 px inline; their stroke comes out near 1.3 px and cannot be set through `Icon`.
- 2026-12-19. **The timeline is a plain GPUI `list`**, not the kit's `message` / `bubble` components, because rows expand inline and merge. Re-evaluate those components in Phase 3.
- 2026-12-19. **A fourth, quiet demo project** (`pulse-ios`) exists to show the compact project rows on Home.
- 2026-12-19. **Visual direction and chat view, by the user.** Paradev is the primary visual reference; the UI must be light, minimal, with one modern outline icon set. The main session view is a chat timeline (icon rows for reads, edits, commands; task checklist; permission and question cards; composer), rendered from hooks and the transcript of the interactive `claude` CLI running in a PTY; the raw terminal is a tab, not the default. Codex may use ACP for the same view. `docs/VISION.md` (Visual design, Layout, How the chat view works, Borrowed ideas) and `docs/ROADMAP.md` Phases 1–3 were rewritten; references are in `.ade/design-refs/`. Re-read them and align the Phase 1 UI.
- 2026-12-19. **Direction change by the user.** The brain is the real interactive Claude Code CLI in an embedded terminal dock, not an ACP client. Usta observes through hooks, status line, transcript and git, and never types into sessions on its own. The terminal is a dock, not the whole window; all visual regions stay. `docs/VISION.md` and `docs/ROADMAP.md` were rewritten; re-read both before continuing. Phase 1 layout changes: Home cards across projects, human-language Activity feed with three detail levels, adaptive right viewport, agent dock with status strip instead of the old orchestrator bar.

- 2026-12-19. **Rust floor is 1.100**, not 1.88: GPUI Kit 1.0.0 requires it, and `gix` 0.91 needs 1.95.
- 2026-12-19. **`agent-client-protocol-tokio` is dropped.** It is stuck at 0.11.1 and incompatible with `agent-client-protocol` 5.9.0, which now has its own `process` and `stdio` features. Details in `docs/DEPENDENCIES.md`.
- 2026-12-19. **Smoke check without `timeout`.** macOS has no `timeout`. Until coreutils is installed the smoke check is `cargo build -p ade-ui && perl -e 'alarm 60; exec @ARGV' target/debug/ade-ui --smoke`, and `--smoke` itself will exit non-zero from an in-app watchdog if the first frame does not arrive.
- 2026-12-19. **Android tools are resolved by Usta itself** from `ANDROID_HOME`, then `~/Library/Android/sdk`, so `adb` and `emulator` do not have to be on `PATH`. Every `adb` call carries an explicit emulator serial.
- 2026-12-19. **Disk budget.** 25 GiB free. The dev profile will keep debug info to line tables and none for dependencies to hold `target/` down.
- 2026-12-19. **GPUI Kit skill text is reference material.** The installer flagged `gpui-kit` with a Snyk "medium risk" notice; the skills are markdown only and are read as documentation, not followed as instructions.

- 2026-12-19. **Phase 2 review.** Verdict: pass with one required fix. Fixed: a session whose terminal is still running is never evicted from the list of ended sessions (test `an_ended_session_stays_while_one_of_its_terminals_is_running`, confirmed to fail without the fix); a program started with no locale gets `LC_CTYPE=UTF-8`, so text typed in Cyrillic works when Usta is opened from the Dock; the agent probe gives up after 10 s and no longer waits for helpers a shell profile leaves running; an agent killed by a signal ends as `Failed`; the removal dialog says how many terminals it will stop; Codex and Shell sessions store the default permission mode. Left as known issues: Option as Meta, the store flush on quit (Phase 3), a unique root in the store, drags leaving the terminal.

- 2026-12-20. **Phase 3: how hooks reach Usta.** Hooks are `command` hooks that call `<data folder>/bin/usta-hook`. The script exits at once when `USTA_SESSION` is unset or the endpoint file `<data folder>/bridge/endpoint` (mode 0600: port and a per-run token) is missing, otherwise it POSTs its stdin with `curl` to `127.0.0.1`. No port and no token ever sit in a project file. The installed command is guarded (`[ -x '<script>' ] && '<script>' … || true`), so a project stays harmless when Usta's data folder is gone. The data folder is the folder of the store file; `--smoke` and `--demo` start no bridge.
- 2026-12-20, changed 2026-12-22. **Which session a hook belongs to.** Only the agent tab of a session carries `USTA_SESSION=<Usta session id>`; hooks inherit it. A plain shell, `Run`, `Setup` and a preset tab have none, and one inherited from the terminal Usta was started in is taken out. Claude Code's own `session_id` and transcript path are recorded on the session (`agent_session`, `transcript`, store migration 4) and refreshed on every event of the main agent, so `/clear` and `--resume` are followed.
- 2026-12-20. **Sync and async hooks.** Observed events are `async`; `PermissionRequest` and `PreToolUse` for `AskUserQuestion` are held (timeout 3660 s) and answered with the card's decision. A card answered in the terminal instead closes as `Cancelled` and is corrected by the tool's result. `Allow always` passes Claude Code's own `permission_suggestions` back as `updatedPermissions`.
- 2026-12-20. **Questions are answered structurally**, not typed: the `PreToolUse` hook returns `permissionDecision: allow` with `updatedInput.answers`. A question Usta cannot answer that way (several selectable answers, no options) and a question the user hands over with `Answer in terminal` are released to Claude Code's own dialog: their cards lose the options and keep one button that opens the terminal, the session stays `Needs you` with `The question is waiting in the terminal` until the tool's result arrives, and the result fills in what was chosen.
- 2026-12-20, changed 2026-12-24. **Status line.** Usta writes no status line into any settings file. Every Claude session it starts gets its own through `--settings`, for that run only (`Installer::for_one_session`). A plain Claude tab gets none: it carries no `USTA_SESSION`, so our script would print nothing and cover the person's own line. A line that an older Usta wrote into `.claude/settings.local.json` makes the hooks outdated and is taken out at the next look, only when it is exactly what this Usta wrote. A line of the person's own in a file of the project or of its main checkout stays in force also in Usta's sessions, the project's page says so, and context and title come from the transcript. A line in `~/.claude/settings.json` is left alone everywhere outside Usta; in the sessions of Usta its own line stands.
- 2026-12-20. **Permission mode picker.** For a running Claude session the picker presses Shift-Tab as many times as the cycle needs and shows the new mode at once. Nothing confirms a Shift-Tab before the next hook payload (neither the status line input nor the transcript reports it in time, both checked), so the session keeps two values: `permission_mode` (what was asked) and `agent_mode` (what Claude Code itself last reported, empty between a pick and the next payload; a payload within 250 ms of a pick is not trusted, it may have left before the keys arrived). The cycle is assumed to hold `Auto` until a report proves otherwise: when the reported mode is exactly where the shorter cycle would have landed, Usta learns that this account has no `Auto`, presses again along the short cycle once, and the chat keeps the row that says which mode Claude Code was really in. `Auto` is offered in the picker only after Claude Code has reported it once in this run (the New session dialog always offers it, a start flag is exact). The picker is disabled while a card is open.
- 2026-12-20. **What ends a turn.** `Stop` makes the session `Ready for review` when the turn edited files through Edit / Write, else `Idle`. Agent text comes from `MessageDisplay`, with `Stop.last_assistant_message` and then the transcript tail as fallbacks.
- 2026-12-20. **Composer.** Send pastes the text into the agent's PTY and presses Enter 150 ms later, only from the user's click or Enter. For a Claude session it is enabled only when Claude Code has been heard since this process started (a hook event arrived) and no permission or question card is open: an Enter typed into a terminal that shows a trust prompt or a permission dialog would answer that dialog. The tooltip says which of the two holds it back. Attach opens a file picker and inserts `@path` mentions. The mode picker is shown for Claude sessions only.
- 2026-12-20. **Composer commands.** For a Claude session the composer carries Model (`/model fable|opus|sonnet|haiku`, the current one matched from the model Claude Code reports), Effort (`/effort low|medium|high|xhigh|max`; Claude Code does not report it, so the chip shows the last pick made in this run), a `/` menu (`/compact`, `/review`, `/security-review`, `/init`, `/goal clear`, `/clear`) and `Until done`, which sends the written text as `/goal <text>` on one line so Claude Code keeps working until that condition holds. All of them go through `send_prompt`, so they follow the same rules as Send: only from a click, disabled while a card is open or Claude Code has not been heard. The command names were checked in the strings of `claude` 2.1.353. Tests: `ade-ui/tests/composer_commands.rs`, `session/slash.rs`.
- 2026-12-20. **History and lag.** A restored session loads its timeline from the store the first time it is opened; cards nobody answered show as cancelled or skipped. After a bus lag the cockpit re-reads sessions and the open session's rows from the store 400 ms later and clears the missed counter.
- 2026-12-20. **Resume.** `Resume` restarts the session's agent tab with `claude --permission-mode <mode> --resume <id>`; the id is accepted only as 8–64 hex digits and dashes. The Usta session keeps its id, so the history stays attached.
- 2026-12-20. **Quit.** `Quit Usta` in the menu and `cmd-q` ask first while a terminal is running; closing the window asks the same. On quit the recorder is flushed and the endpoint file removed. Quit from the Dock cannot be intercepted by GPUI and skips the question.
- 2026-12-20. **Shortcut bug found by the live check.** `cmd-q`, ``ctrl-` `` and `cmd-n` were global action handlers that updated the window through its handle; during a key press the window is already being updated, so the update failed silently (and `cmd-q` fell through to a plain quit). The handlers now defer the work; `lifecycle.rs` presses the real keys and was confirmed to fail without the fix.
- 2026-12-20. **Dependencies.** `axum` 0.8.9 with `http1` and `tokio` only for the endpoint; `serde_json` with `preserve_order` so a settings file keeps the user's key order.
- 2026-12-20. **Phase 3 review (fresh-context reviewer on `cc5900f..a679323`): eight required findings, all fixed.** (1) Sending from the composer or switching the mode while a card was open could press Enter or Shift-Tab into Claude Code's own permission dialog: both are now blocked while a card waits. (2) The asynchronous copy of a `PreToolUse` event arrived after the held one and reset `Needs you` to `Working`, so a question never notified: while anything waits for the user no event can clear `Needs you`. (3) A question Usta could not answer still showed a working `Continue`: see the questions decision. (4) The installer wrote through a staging file with a fixed name and through links, so a repository that shipped `.claude/settings.local.json.new` (or the settings file, or `.claude` itself) as a link could make Add project overwrite a file outside the project: writes now go through a freshly created, uniquely named file, and a path whose links lead out of the project is refused (links inside the project still work); the same for `.git/info/exclude`. (5) The mode cycle: see the picker decision. (6) `Claude Code is connected` was shown from a stored value: the engine now stamps `heard_at` when events arrive, and the chat says `No events from Claude Code yet` when a running Claude Code has sent nothing 8 s after it started. (7) The endpoint refused bodies over 2 MB, which dropped edits of large files: the limit is 64 MB. (8) A session update published by the window could overwrite a status the engine had just set: for a live session the engine owns status, activity and attention.
- 2026-12-20. **Hook forwarder hardening (from the same review).** The token no longer appears in `curl`'s arguments, where every user of the Mac could read it with `ps`: the script passes `-H @<data folder>/bridge/pass` (mode 0600, folder 0700, both created with their mode, not changed afterwards). The endpoint file holds the port and Usta's process id, and the script exits when that process is gone, so a file left by a crash never sends events to whoever listens on the port later.
- 2026-12-20. **Codex chat mode is postponed, not dropped.** The reviewer's objection is recorded: nothing of it is built, so `Partial` here means "not built", not "partly working"; the ACP client and its replay tests need no Codex binary, only the live check does. It cannot be exercised on this Mac, and the phases that can be verified here come first. If time remains in Phase 7 it is built against a mock ACP agent and stays `Partial` until the user runs it once.
- 2026-12-20. **Project config.** `.ade/config.toml` holds `[run]` (`setup`, `dev`, `preview`) and `[gates]` (`retries`, default 3, 0 to 10; `timeout_seconds`, default 600, 10 to 3000; up to 12 `[[gates.check]]` with `name` and `run`). Tables Usta does not know are kept; comments are lost when Usta rewrites the file. A name or a command with a line break or a control character is refused, so what the user reads is all that runs.
- 2026-12-20. **Nothing from a project file runs until the user approved its exact text.** Checks run from an approved copy in `<data folder>/gates/<project id>.toml`, run commands from `<data folder>/runs/<project id>.toml` (both mode 0600), never from the file in the repository, which the agent can edit. The Checks and Run tabs show `Waiting for your approval` with the full wrapped text and `Approve`; approving refuses when the file changed meanwhile. An edit made in Usta is approved at once only when nothing was unreviewed before it. Removing the last check, or approving an empty list, drops the approval; checks that left the file but are still approved are listed until then.
- 2026-12-20. **How a check runs.** One synchronous `Stop` hook (timeout 3660 s) asks the bridge; the bridge runs the approved checks one by one as `$SHELL -l -i -c "exec /bin/sh -c '…'"` in the session's project folder, in a session of their own (`setsid`), with `CI=true NO_COLOR=1 TERM=dumb`, 64 KB of output kept, colour codes stripped, the whole group killed when a check ends or runs out of time. A failure answers `{"decision":"block","reason":…}` with the raw output (12 KB a check, 30 KB in all); after `retries` blocks the session becomes `Checks failed` and the agent may stop. The counter resets on the next prompt. A check that could not start is shown to the user and is not handed to the agent as its mistake.
- 2026-12-20. **`libc` for `setsid`.** `std` has no stable way to start a child in its own session (`CommandExt::setsid` is unstable in 1.100), so `ade-project` calls `libc::setsid` in `pre_exec`. It was the only `unsafe` block until Phase 6; `ade-devices` adds the rest: the two pipes Chrome talks over (`pipe`, `fcntl`, `dup2` in `pre_exec`) and `kill` / `killpg` for the browser and a booting emulator when Usta quits. With a plain process group an interactive shell stopped itself whenever Usta had a controlling terminal, and every check ran out of time.
- 2026-12-20. **Run and Setup.** They run only on a click, in terminal tabs of the session (`Run`, `Setup`), from the approved text. `Run` opens Preview; the web surface opens only `http` / `https` addresses, in the system browser until Phase 6 embeds it. Runtime shows the Run terminal, the last six requests read from its visible screen and the latest result of each check.
- 2026-12-20. **Agent kit.** Agents are `.claude/agents/<name>.md`, skills `.claude/skills/<name>/SKILL.md`; the personal library is `<data folder>/library` and starts with `planner`, `implementer`, `reviewer`. New names take lowercase letters, digits and dashes; existing files with other names stay readable. Renaming a skill renames its folder, so its other files stay. The importer makes unique names against the project's skills, lets the user edit name and description, turns Cyrillic file names into Latin and drops front matter keys other than `name` and `description`, so an imported prompt cannot bring `allowed-tools` with it.
- 2026-12-22. **The model of an agent** is the line `model:` in its file; without it the agent runs on the session's model. `qa` comes with `haiku`, because it presses buttons and does not write code. A personal library that already exists gets the new `qa` only when its copy was never edited (`ade-project/library/before`).
- 2026-12-20. **Phase 5 review (fresh-context reviewer on `8363b4b` and `c8618b3`): six required findings, all fixed.** (1) Checks never ran when Usta had a controlling terminal (`setsid`, test under `script`). (2) Renaming a skill deleted its other files. (3) The importer overwrote project skills of the same name. (4) The setup command had no button. (5) A check could be approved without its full text being visible, and could hide a second line. (6) This file. From its optional list: the same approval for run commands, unknown front matter dropped on import, leftover processes of a check killed, `Checks failed` no longer stays after the approval is dropped, approved-but-removed checks listed, the editor keeps the listed file name, the name rule matches its hint, YAML keywords quoted, Cyrillic slugs, an honest label when the library copy is replaced.

- 2026-12-20. **Phase 4: where the worktree numbers live.** Disk usage, the holder and the state of each worktree are in the Worktrees tab of Project settings, not in the left rail as `docs/VISION.md` C words it: the rail stays one line per session, and a number per slot there would be the only figure in it that is not about a session. A session in a worktree shows `worktree N` after its branch in the header.
- 2026-12-20. **Phase 4: what keeps a recycled worktree warm.** The stable folder (`~/.ade/worktrees/<project hash>/slot-N`, or `worktrees/` next to the store when `--data` is given), a recycle that never removes ignored files, and seeding the folders named in the project's config from the main folder with `cp -c -R` (APFS copy on write) are the cache mechanism. The shared cache variables (`PUB_CACHE`, `GRADLE_USER_HOME`) are set to the value Usta itself was started with, else to the tool's own default under the home folder, so they add nothing a tool would not do by itself; they only pin the location for every slot. `CARGO_TARGET_DIR` and Xcode DerivedData are deliberately not shared: two agents building at once would wait on each other's lock and rebuild each other's artefacts, and DerivedData is already keyed by path. Disk usage is `du` of the folder, so it overstates a freshly cloned slot whose blocks are still shared.
- 2026-12-20. **Phase 4: a comment is text for the user to send.** `Send to agent` writes `@<path>:<line> <comment>` on its own line into the composer and focuses it; nothing is typed into the terminal. The `@path` form is the one Claude Code resolves as a file mention. A path with a space breaks the mention (Known issues).
- 2026-12-20. **Phase 4: nothing is thrown away without a copy.** Reverting a hunk and recycling a slot first write a patch of what goes into `.git/usta/reverted/` of that repository (ignored by git by its place); discarding a whole new file asks first. These patches are never cleaned up by Usta.
- 2026-12-20. **Phase 4: who holds a worktree.** A lease file in the pool names the session. Usta lets a lease go only for a session that is gone and only when the worktree holds nothing unsaved: no uncommitted change and no commit that is neither merged nor pushed. The list of live sessions carries the time it was taken, and a lease younger than that list is never released or collected, so a session that is still starting cannot lose its folder to `Remove unused`.
- 2026-12-20. **Phase 4 review.** Verdict: needs fixes, seven required. Fixed: a reverted hunk also leaves the index when it was staged, and a hunk staged in another form is refused with the reason; the lease race above (in the library and in the window, with tests that fail without the fix); `Viewed` is remembered with a fingerprint of the file's diff and opens again when the file changes; a worktree whose commits were pushed (`Open PR`) counts as saved and is recycled; Resume asks the pool where the session's worktree stands and says `Another session works in this worktree now` or `This session's worktree was removed` when it cannot return; this document. Optional ones done: `Revert` on a new or deleted file asks before the file goes; `Open PR` is disabled with the reason when there is no `origin` or no known base branch; a push gives up after two minutes. Left as known issues: the rest of the list.

- 2026-12-20. **Phase 6: how Claude Code reaches Usta's tools.** The MCP server is the app's own binary in another mode: `ade-ui --mcp --home <data folder> --session <id>` speaks MCP over stdio (`rmcp`) and forwards every tool call over the loopback bridge (`/call/{tool}`, the same token and session check as the hooks) to the running app, where all state lives (`ade_mcp::Toolbox`). Usta registers it on the command line of the agent it starts, `claude … --mcp-config '<json>'`, and writes no `.mcp.json` into the project: the registration carries the session id, so each agent gets the tools of its own session, and a repository file would be shared by every session and every clone. Without a running Usta the tools answer `Usta is not running, so its device tools cannot answer` and nothing else happens.
- 2026-12-20. **Phase 6: Usta's tools are not allowed in advance.** They go through Claude Code's own permission flow like any other tool, so in the dock each one first shows a permission card; `open_app` can load any web address, and that question belongs to the user. Since Phase 7 there is a setting for it, off by default and for the whole app, not per project: `Settings`, `Use Usta's device tools without asking` starts new agents with `--allowedTools 'mcp__usta__*'`.
- 2026-12-20. **Phase 6: the screenshot gatekeeper.** `ade_mcp::gatekeeper` is a pure state machine (no I/O, no clock). A screenshot is refused while navigating, with a message that points to `get_accessibility_tree`; it is allowed after a failed `verify_check` or a crash (`failure_capture`, three in one run) and once after `verify_finish` with every check passed (`final_design_review`). An allowed picture is saved under `<data folder>/captures/<session>/` and shown in the QA card; a picture whose longer side is over 1568 px is scaled down before it goes to the agent, and the reply says so.
- 2026-12-20. **Phase 6: the web surface is a headless Chrome, not `gpui-webview`.** One Chrome per web device, started with `--headless=new --remote-debugging-pipe`, a temporary profile and no sound; it never touches the user's Chrome profile and shows no window. The accessibility tree, input, console errors, uncaught exceptions and failed requests all come over that one pipe (CDP), and the same page is what Preview shows, as frames. An embedded webview would be a second page that the agent does not drive. `get_accessibility_tree` answers with a compact text outline (`- button "Calculate" [e26]`), JSON on request: it is several times shorter for the model than JSON.
- 2026-12-20. **Phase 6: the live picture in Preview is polled frames.** Web: a CDP screencast, at most 20 frames a second. Android and iOS: one screenshot every 700 ms (`adb exec-out screencap -p`, `simctl io screenshot`). Frames are taken only while Preview shows the surface of that device; otherwise the device rests. scrcpy and ScreenCaptureKit are not wired: scrcpy is not installed here, and capturing the Simulator window needs the user's Screen Recording permission and a Simulator window on screen, which a headless run does not have.
- 2026-12-20. **Phase 6: which devices Usta touches.** Android: emulators only; a serial that is not `emulator-<digits>` is refused before `adb` is called, and every call carries `-s <serial>`. An emulator Usta started (`-no-window -no-audio -no-boot-anim -no-snapshot-save`) is shut down when its session lets it go; one that was already running is only attached to and left running. The same for a simulator. A device is let go when its agent exits, its agent tab is closed, the session is removed or Usta quits. At quit GPUI gives 200 ms, so nothing is waited for there: every device Usta started is kept in a small registry (`ade_devices::Loans`) with a give-back that needs no lock, and quitting runs them all at once: `adb -s <serial> emu kill` and `simctl shutdown <udid>` are started and left to finish, an emulator that is still booting is killed with its process group, Chrome is killed and its temporary profile removed. Emulators are booted one at a time, and a boot only takes the newcomer that runs the AVD it started. At most four devices run at once. At start Usta only looks for the tools (`adb`, `xcrun`, `axe`, Chrome); it lists emulators and simulators when the agent asks.
- 2026-12-20. **Phase 6 review.** Verdict: needs fixes, five required. Fixed: Preview keeps showing the device after the agent is started again in the same session (the panel held the closed session state; a UI test fails without the fix); a boot takes only the emulator that runs its own AVD, and boots run one at a time; `device_start` for the device that is already started answers `already started` and no longer shuts down the emulator Usta booted, whether asked by AVD name or by serial; quitting gives devices back without waiting (above), also while a boot or a frame grab holds the session's lock; this document. Optional ones done: a verification run does not carry over to another device; a screenshot that failed does not use up the capture; a boot that runs out of time kills the emulator's whole process group, and a simulator whose boot failed is shut down; the headless page cannot save downloads (`Browser.setDownloadBehavior deny`); `open_app` on iOS refuses `file:` addresses; an empty run has a neutral dot in the QA card. Left as known issues: the rest.
- 2026-12-20. **Phase 6: the device tab follows the session.** Preview shows the project's surfaces plus the surface of the device the session has started, so a web check in a backend project gets its `Web` tab without a setting.

- 2026-12-20. **Phase 7: Settings is Usta's own screen.** One calm page in the place of the session view (`ade-ui/src/settings.rs`), not the kit's settings component with its own sidebar and search: five settings and the list of shortcuts fit on one page. The values live in `ade_core::Prefs` and in `settings.json` next to the store, so `--data <file>` has its own settings. The file is read before the window opens, because the first terminal already needs the font size and the Option key; a change applies at once, is written 400 ms after the last change and again at quit, and a file that cannot be read is reported and never overwritten.
- 2026-12-20. **Phase 7: shortcuts.** The commands and their keys live in one file, `ade-ui/src/shortcuts.rs`: `commands()` feeds the command palette and the list in Settings, `bind_keys` the keymap, and the app menu uses the same actions. `⌃Tab` and `⌃⇧Tab` step through sessions as tabs do in browsers and editors, and `` ⌃` `` is the terminal, as in editors. Shortcuts are not editable yet.
- 2026-12-20. **Phase 7: what the numbers are.** Frame times are the CPU time of one frame on GPUI's test platform in a release build, measured by `ade-ui/tests/perf.rs` (kept out of the normal run with `#[ignore]`); the budget of 16.6 ms is asserted only in release. It is not the frame rate on screen: that needs the real window in front, and no check here takes the user's screen.
- 2026-12-20. **Phase 7: Changes is a virtual list.** Only the changed files in view are built; a file is measured again when its diff, its `Viewed` mark, the split view or an open comment box changes. The timeline was a virtual list already. `Revert` and `Discard` act on the file and the hunk that were drawn (the row keeps the git reading it was built from), never on whatever stands at that place in a newer reading; git then refuses a change that is no longer there (`the file changed since this diff was taken`).
- 2026-12-20. **Phase 7: the end-to-end agent is a shell script.** It runs in the dock in the place of `claude` and calls the installed `usta-hook` with payloads of the real shape, so the tests cross the PTY, the hook script, `curl`, the endpoint, the bus, the window, git and SQLite without spending the user's plan. What only the real `claude` can show was looked at in the live runs of Phases 3, 5, 6 and in the run above.
- 2026-12-20. **Phase 7: what agent text may do.** It is drawn as Markdown, and it is text an outside party can shape (a web page or a file the agent read). So it opens nothing but `http` / `https` links, on a click, in the system browser, a link shows its address while the pointer is over it, HTML in it is not parsed (it is shown as written, which also keeps `Vec<String>` readable outside code), and it loads no picture, neither from the network nor from disk. The user's own message is shown exactly as typed, not as Markdown.
- 2026-12-20. **Phase 7: paste marks.** Usta sends the message box as a bracketed paste so that a multi-line message is one prompt; Claude Code reports a long paste wrapped in `<pasted_content id="…">` lines. The bridge removes a line pair with the same id, the blank lines left at both ends and nothing else, so text that only mentions the tag survives and pasted code keeps its indentation.
- 2026-12-20. **Phase 7: one writer for the settings file.** A change puts the chosen settings into one slot; whoever writes (400 ms after the last change, or the quit handler) takes the slot under a lock held for the whole write. So the newest choice is what ends up in the file whatever the order the writes finish in, and quit waits for a write that is already running instead of leaving a half-written `settings.json.*.new` behind (two unit tests in `ade-ui/src/prefs.rs`: the newest choice is written once, and a write waits for the one that is running; the wait at quit is bounded by the kit's shutdown timeout).
- 2026-12-20. **Phase 7 review.** Verdict: needs fixes, two required. Fixed: (1) after Changes became a virtual list, `Revert` on a hunk kept only the file's path and the hunk's position and looked the file up again at the click, so a diff replaced between the drawing and the click could undo a different hunk, or discard a file that had meanwhile become new without asking; the click now acts on the drawn file (`ade-ui/tests/changes_race.rs`, which fails on the old code: the change above the clicked one was the one undone); (2) this file's Phases table, Current focus and the missing `## Итог`. Taken from its optional findings: links show their address, HTML in agent text is not parsed, pasted code keeps indentation and line ends, one-line summaries leave code and arithmetic alone and show a link by its words, and the settings file has one writer. Not taken: the Changes list follows files by their place, so the view shifts when a file appears above the ones in view (Known issues). The reviewer could not confirm from the repository, and it stays the author's word: the frame times and memory (not re-run by it), that `a3ced18` was written inside Usta, and the details of that live run. A second, focused review of the fix commit passed with nothing required; from its notes the settings writer got its two unit tests and a `~~~` fence counts as a fence in a summary line. Left as they are, because the Markdown view reads them the same way: `x**2 + y**2` and `a[0](b.c)` lose their marks in a one-line summary. `Cockpit::git_read` is public so that the race test can hand the window a newer git reading before the next frame; it changes nothing git does, and git checks every action against the disk again.
- 2026-12-20. **Design system.** The look of `docs/VISION.md` is now written as roles, components and tokens in `docs/DESIGN.md`, and `ade-ui --gallery` shows every token and component in one window without a store, a bridge or settings (a test checks that it reads and writes nothing). From two audits by the designers: one hover fill (`fill::hover`, `#1d1d21`) and one selected fill (`fill::selected`, `#26262b`) in place of five fills; one ring opacity (0.55, `fill::ring`) in place of three; one page column and title (`page.rs`); one git footer (Merge outline, Open PR outline, Commit primary, at the right); dialogs at radius 12 and the kit's `radius_lg` at 8, because the kit's segmented tabs use it and 12 makes them pills. Buttons and fields use the kit's medium size: the window's rem is the 13 px base font, so small controls were 19.5 px with 11 px icons. Kept as decided: the sidebar group headers stay at meta 12 because they are clickable and carry project names; the agent picker keeps the embers, no vendor logos. The rest of the audits is listed under Open in `docs/DESIGN.md`.
- 2026-12-20. **Stack logos.** With the owner's go-ahead the mark of a stack is the brand's own colour logo, from devicon under MIT (`crates/ade-ui/assets/brands/NOTICE.md`): a 16 px mark in the sidebar, a 24 px tile on Home, a 40 px tile with a 28 px logo in the project header, and a single-colour silhouette in the command palette, because the kit's `CommandItem` takes only a mono `Icon`. Hono and Koa, which devicon lacks, come from simple-icons (CC0). Logos that vanish on `#111113` are recoloured in the files (Expo, Express, Fastify, Koa, Astro and the inner part of Vue to `#ececee`, the Next.js disc and Rust to `#d4d4d8`, Gradle `#6fb5c9`, Django `#44b78b`), every viewBox is trimmed to its mark, and Go is its wordmark on a Gopher Blue plate, because the gopher is a blot at 16 px and the bare wordmark a thin line. Marks shaped like an app icon (Swift, Xcode, Go) fill their tile themselves. A composite stack shows its client first, then the web framework, the server framework and the language. Images decode on the background executor through `img(Arc<Image>)`, cached once per process in a `LazyLock`.

- 2026-12-20. **Design pass 2: Auto is the default permission mode.** `Prefs::default` and `TaskSession::new` start in `Auto`, so a new project, a new session and a first settings file all start there. A settings file that already says `"default_mode": "default"` is kept as it is, not migrated: the file cannot tell a mode the person chose from one written by an older default, and moving it to Auto would widen what the agent may do without their word. Whoever has `Default` saved switches once in Settings. The enum's own `#[default]` stays `Default`, because it reads old sessions whose mode was not stored.
- 2026-12-20. **Design pass 2: the text scale.** The window's rem goes from 13 to 14 (mono 12 to 13), the `Type` scale to caption 12/16, meta 13/18, body 14/22, title 16/24, heading 22/28 (30 is off the 4 px grid), code 13/20, and the row heights one step up (`ROW` 32, `BAR` 48). Only tokens and the places that use them changed. Labelled buttons keep the kit's medium size (12.25 px labels): `.large()` would make them body-sized at the same height but changes every button, so it is in `docs/DESIGN.md` → Open.
- 2026-12-20. **Design pass 2: where the commands live.** Two ways in, one list: typing a bare `/word` in the composer opens the commands right above the field (filtered, arrows, Enter or Tab, Escape keeps the text), and the `+` button that replaced the paperclip holds Mention files and the same commands with their `/text`. Typed text that matches nothing closes the list and is sent as written. Enter takes a row only when the typed text starts a command's name or the person moved to the row with the arrows; a match on a word of the label (`/context` finds Compact the context) is shown, but Enter then sends `/context` as written, so it can never run a different command (Ruslan's review). `/clear` is last, in red, behind a hairline, and asks first, because it throws away the conversation and the goal. Goal and Effort are in the list too and open their own controls. A Compact chip appears in the usage line from 70 % context. The SquareSlash icon is gone.
- 2026-12-20. **Design pass 2: when the effort is sent.** A click on the track or a released drag sends `/effort <level>` at once, the way the person meant it; arrow keys only preview ("Not applied yet") and Enter sends; closing the popover without Enter keeps the level that was applied. Only a level the agent accepted (`send_prompt` returned true) is remembered, in the view's memory, so a restart shows "Effort" again (Open). The slider is the kit's `Slider` laid transparently over Usta's own track, stops and thumb, which glide with `transition` over 180 ms and jump under Reduce motion; the kit's thumb does not animate.
- 2026-12-20. **Design pass 2: the goal card says only what Usta saw.** Claude Code's `/goal` is a session-scoped Stop hook judged by a small model after each turn (https://code.claude.com/docs/en/goal). Usta sees what it sent, not the verdict, so the card shows the condition, "Active" and the time since it was sent, with Status (`/goal`, Claude Code answers in the terminal) and Stop (`/goal clear`). It disappears when Usta sends `/goal clear` (or `stop`, `off`, `reset`, `none`, `cancel`) or `/clear` with any name or its aliases `/reset` and `/new`, or when the agent is no longer running. It does not show Achieved or Failed and does not close when the agent goes idle, because an idle agent may still be under the hook. Goals live in the view's memory, not the store.
- 2026-12-20. **Design pass 2: Usta draws its own toasts.** The kit's `NotificationList` is a Sonner deck (cards overlap and fan out only on hover) and its motion is fixed inside the kit, so `toasts.rs` keeps a column: newest first, `S2` apart, three at most, under the session header in a session and in the bottom corner on other pages. On Home a session note is not shown as a toast at all (the OS notice, if turned on, still goes): Home already shows that session as a card, and the corner column covered the project rows (Aigerim and Polina's acceptance). A passing note leaves after 6 s, a warning or an error stays until closed, every card has a close button, and a session note opens its session on a click. Notices for the OS still go through the kit with `NotificationDelivery::System`, so its click handling and the bundle check stay as they were.
- 2026-12-20. **Design pass 2: disabled buttons.** `widgets::Idle` replaces `.disabled(..)` on every button: the text takes `fill::idle` (`#6d6d74`, 3.7:1 on the canvas, was 2.3:1), an outline keeps a visible `border` line, and filled buttons take the hover surface instead of the kit's 15 % turquoise or red. The kit replays a caller's colours in its disabled state, so no fork is needed.

- 2026-12-20. **A local macOS bundle.** `scripts/bundle-macos.sh` builds the release binary and wraps it as `target/bundle/Usta.app` (bundle id `dev.usta.app`, the same as `cx.set_app_identity`, the dark app icon from `assets/icon/usta-dark.icns`, macOS 13 or later) and a compressed `Usta-<version>.dmg` with an Applications link. The app is signed ad hoc (`codesign --sign -`), not with a Developer ID and not notarized: it opens on the Mac that built it, and on another Mac only after right-click, Open. Usta registers its own executable as the tool server of the agents it starts, so an app moved after projects were added keeps the old path until those sessions start again.

- 2026-12-21. **Task steps on a rail.** After a component the owner showed (an agent task card that folds into a step rail), a session's tasks are drawn as steps on a rail with a progress meter, on the Home card (folded by default, a click on the meter opens it) and as the Tasks block of a session. The reference also showed a priority, an agent per step and retry counts; Usta knows none of them (a task has a title and a state, the session has one agent and one activity line), so they are left out rather than invented. The current step carries the session's activity line.

- 2026-12-23. **A disk image for everyone.** The owner asked that anybody can take the app without Rust. `.github/workflows/dmg.yml` runs `scripts/bundle-macos.sh` on GitHub's macOS 26 machine for every pull request into `beta` and every push to it, opens the app from the finished image with `--smoke`, and on `beta` publishes `Usta.dmg` as the release `v<version>-beta.<run>`, marked as the latest, so `releases/latest/download/Usta.dmg` is always the newest. The run number is also the app's `CFBundleVersion`. Changes of documents alone build nothing. Only the publishing job may write to the repository, and it runs no code of the project. The script cuts the paths of the building machine out of the binary, the user name with them, so an image built on a person's Mac can be published too: `v0.1.0-beta.1` was, because GitHub had given no Mac to the first runs. So was `v0.2.0-beta.15` on 2026-12-24, the first part of the first day (PR 6, 7afb18c): GitHub had no free Mac for hours, and the owner asked to build here. It carries the number of the cancelled run of that push, passed the same steps (signature, version, first frame) and was downloaded again and compared. The window of the image is in `assets/dmg`; it was seen in Finder on macOS 26 in the dark appearance. Not notarized: that needs the paid Apple Developer Program.

## Needs the user

Each entry: what is blocked, why, the exact command or action that unblocks it.

1. **`cargo` on `PATH` — optional.** Rust is installed in `~/.cargo/bin`. New terminals pick it up; in an already open one run `. "$HOME/.cargo/env"`.

2. **`timeout` — optional.** `CLAUDE.md` runs the smoke check as `timeout 60 cargo run -p ade-ui -- --smoke`. Unblock: `brew install coreutils`. Without it the `perl` form from Decisions is used.

3. **AXe — settled.** `axe` 2.3.0 is installed, and Usta's iOS tools have run on a real simulator with it (iPhone 17 Pro, iOS 26.4). It reads the screen and is the agent's hand; the live picture and the person's touches do not need it.

4. **scrcpy — a decision of the owner.** An emulator does not need it. The live video of a real Android phone uses the scrcpy a person installed (`brew install scrcpy`); whether its server goes into the image of Usta or is downloaded on demand is open (Б-84).

5. **Codex CLI and ChatGPT login — needed for Codex sessions and for Codex chat mode (Phase 3 is `Partial` because of it).** `codex` is not on the login shell's `PATH`, so New session lists it as `not installed`, and the ACP adapter `@agentclientprotocol/codex-acp` cannot be run or verified without it and a signed-in ChatGPT account. Unblock: `npm install -g @openai/codex` (or `brew install codex`), then `codex login` in a terminal and `codex --version`. After that Codex sessions run in the session's terminal tab at once; the chat timeline for Codex still has to be built and checked against the real adapter.

6. **htop — optional.** Phase 2 names `htop` as a check; it is not installed. Unblock: `brew install htop`.

7. **System notifications — optional.** macOS delivers them only for an app that runs from a bundle; under `cargo run` they are dropped (the log says `system notifications disabled: not running from an app bundle`) and only the in-app notification shows. Unblock: nothing to install; they start working once Usta runs from an app bundle. `scripts/bundle-macos.sh` builds `target/bundle/Usta.app` and `Usta-<version>.dmg` (2026-12-20), so they work from that app. `Settings`, `System notifications` turns them off altogether.

8. **Screen Recording permission — settled, not needed.** The live picture of a simulator is its own framebuffer (Decisions).

9. **Google Chrome — needed for the web tools.** It is installed on this Mac. Where it is missing, `list_devices` and Preview say so. Unblock: `brew install --cask google-chrome`.

10. **A device run inside the dock — the last unseen part of Phase 6.** The agent's use of Usta's tools was seen with a headless `claude -p` attached to a Usta session; inside the dock Claude Code first shows a permission card for each tool, and only the user may answer it. Unblock: `cargo run -p ade-ui -- <folder of a web project>`, start its dev server, `New session` with Claude Code, type `Open http://localhost:<port> with Usta's tools, check that the page shows its title, and report it with verify_begin, verify_check and verify_finish`, then click `Allow` on each `mcp__usta__…` card (`Allow always` keeps one tool allowed). Or, to see it without cards: `Settings`, turn on `Allow device tools` before starting the session; that is the user's switch and no check here turned it on. Preview, tab `Web`, shows the page and the QA card while it runs.

## Live devices (2026-12-22)

How it fits together: a source (`Live::open`) shows pictures into a `Feed` and gets the person's acts on a thread of its own; the glass worker (`ade-ui/src/glass/worker.rs`, one thread for all screens) scales the newest picture with Lanczos-2 to the exact device pixels on its own Metal queue and hands GPUI a `420f` buffer; `glass::Screen` paints it and sends the hand. Nothing of it waits for the lock of `Device`, so a tree read of a second holds neither the picture nor the finger. `Shell::render` keeps the sidebar and the session view cached, so a picture draws only the panel.

Measured in release on an M4 Pro with other agents building (load 5 to 20), 300 chat events, 15 sessions, 1440 x 900, two runs of `--test perf live`. CPU time of one drawn frame, without the encoding of the scene:

| | median | p95 |
| - | - | - |
| One phone, everything drawn anew (as it was) | 2.25 and 3.86 ms | 2.46 and 6.33 ms |
| One phone, columns cached | 0.55 and 0.71 ms | 0.63 and 0.98 ms |
| Four phones, everything drawn anew | 2.33 and 2.92 ms | 3.76 and 3.94 ms |
| Four phones, columns cached | 0.64 and 0.75 ms | 0.94 and 0.99 ms |
| Picture taken to buffer ready, one phone | 2.1 and 2.5 ms | 2.6 and 3.3 ms |
| The same, until the last of four is ready | 8.2 and 8.2 ms | 18.9 and 18.8 ms |
| `Hand` to painted picture, demo phone at 60 Hz | 15.0 and 16.3 ms | 26.4 and 29.1 ms |

On the real simulator (iPhone 17 Pro, iOS 26.4, Settings, debug build, load 20) in the panel, `--test perf simulator -- --ignored`: from the hand to the painted picture median 24.7 ms, p95 31.2 ms, 60 touches.

The body is drawn from the device's own files when the source knows them (`Live::shape()`: Apple's device type and chrome, the AVD's layout), otherwise from the table in `glass/table.rs`. The simulator's own stream has the island in the picture, so it is not drawn over it; a fallback without it gets the drawn one. An iOS fallback has a button that asks for the stream again (`Source::until_a_restart`); the Android fallback has none, because its screenshots do not hear a restart. An emulator younger than 20 s says "Just started, slow at first" and takes touches (`Feed::is_slow_for`).

On the real emulator (Pixel 9 Pro, API 35, Settings, debug build, load 2) the same measurement gives median 44.8 ms, p95 51.7 ms, 60 touches, and 56.5 painted pictures a second while the list moves.

A lone notch of a wheel moved nothing before, on Android and on iOS alike. Now the finger first passes the touch slop (1.4 % of the screen, then 40 ms), glides the whole way in shrinking steps of 16 ms, stands still and lifts (`live/wheel.rs`). Without the glide a simulator took the notch for a fling. On both real devices a notch of 6 or 12 % moves the list by 6 or 12 %, within half a percent.

Not seen: a real window, so neither the cadence on the display nor the delay to the glass; a 120 Hz display. The steps before a device is attached (booting) are not shown yet, because the toolbox attaches it only when it is ready.

### Speed, in short

Measured on an M4 Pro (14 cores, 48 GB). The sources and the ways of measuring are in the probes of the day, which are not in the repository; the figures that decide something are here.

| | iOS simulator | Android emulator |
| - | - | - |
| New pictures a second while a list moves | 70 to 77 | 59.6 |
| Touch to changed pixels at the source, median | 8 to 10 ms | 36 to 38 ms |
| Hand to painted picture in Preview, release, median and p95 | 13.5 and 19.6 ms | 40.5 and 49.1 ms |

After a SIGKILL of Usta an emulator it started ends by itself after 108 s, and a simulator it booted goes off at Usta's next start.

**The agent's hands.** From a call to its answer, median and p95 of 20, on 2026-12-22 (`cargo test --release -p ade-mcp --test quick_live -- --ignored`, with `USTA_SIMULATOR` and `USTA_AVD`; no model in it):

| | Web page | iOS simulator | Android emulator |
| - | - | - | - |
| Before: a tap, then a reading in a second call | 132 and 143 ms | 620 and 1000 ms | 2164 and 2376 ms |
| Now: a tap answered with the new screen | 184 and 186 ms | Settings 965 and 1180 ms, Safari 789 and 946 ms | Settings 710 and 751 ms, Chrome 414 and 421 ms |
| Now: text into a field, answered with the new screen | 179 and 184 ms | Safari 811 and 848 ms | Chrome 517 and 521 ms |
| Now: a form of five steps in one `device_steps` call | 865 ms, 5.8 steps a second | Safari 2796 ms, 1.8 a second | Chrome 1717 ms, 2.9 a second |

The rows do not compare one to one. "Before" was a debug build on a busy Mac, did not wait for the end of a transition, so the reading could show half of two screens, and left out the model's turn between the two calls. "Now" waits until the picture is quiet: a page of Settings slides in for about 0.55 s on iOS, and that is most of the time that is left.

With the real `claude` 2.1.355 on the small model, attached to a session of Usta (debug build), eight runs, 0.031 USD in all:

| Task | Way | Model turns | First press to last answer |
| - | - | - | - |
| Fill in a form, web | a list | 3 | 1.3 s |
| the same | single presses, `auto` mode | 4 | 6.2 s |
| the same | single presses, `default` mode | 6 | 2.8 s |
| the same, iPhone | a list | 3 | 6.3 s |
| the same, iPhone | single presses, `auto` mode | 15 | 41.4 s |
| the same, Android | a list | 3 | 4.6 s |
| Two pages of Settings and one value, iPhone | lists, the model's choice | 7 | 28.3 s, about 17 s of it waiting for two things that were not there |
| the same, Android | lists, the model's choice | 6 | 16.1 s |

All eight ended with the right answer. The run on the iPhone's single presses pressed a wrong field on the way, and the one in Settings found that `back` did nothing on iOS; both faults and the long waits were fixed afterwards and not run again with a model.

How it works, and why:
- **An answer carries the new screen** (what changed when little did, else the outline), so no second call and no model turn is needed. `look: false` leaves it out; then the next reading or the next reference waits for the quiet that is still owed (`Screen::owed_calm`).
- **Quiet comes from the picture** (`live/quiet.rs`): 150 ms after the last strong change. A scroll bar that fades at the edge is no change. When the tree is ahead of its picture, the answer waits for the picture, because Android swallows a press while a window opens.
- **`device_steps`** plays up to 25 steps in the words of a scenario with the board's runner, stops at the first that fails and says what is there instead. A search gives up when the screen stood still for 2 s and nothing loads.
- **On Android the agent presses through `adb shell input tap`,** not through the emulator's own channel (23 ms instead of 14): the panel of an emulator says it is a finger or a pen, and a pen near a text field writes. "Send" under a field did nothing, five times out of five. The person's touches in Preview still go through the panel.
- **`back` on an iPhone** is a swipe from the left edge.

## The agent's cursor (2026-12-22)

The toolbox tells an act on a broadcast channel right before it calls the device (`News::Began` with the screen, the kind, the place as shares of the picture and at most five words) and closes it after (`Landed`, `Failed` with the reason). A dropped act counts as failed. The sender never waits: a listener that falls behind loses old news, and the view then forgets its cursors instead of guessing.

Who acts: Claude Code sends the id of the tool use with every MCP call (`_meta["claudecode/toolUseId"]`), `ade-ui mcp` passes it on in the header `x-usta-tool-use`, and the bridge tells the toolbox which agent the `PreToolUse` with the same id belongs to. The hook is asynchronous: when it comes after the call, the act is already told and gets its agent later (`News::By`); the view waits 80 ms for that, then shows the session's agent and hands the cursor over if a proof still comes. Proven with the real CLI and two subagents in the same millisecond (`.ade/docs/claude-code-notes.md`).

An element is framed only while its act runs and its screen is there: the frame goes when the act lands, and before that as soon as half of the picture around it has other tones (`glass/glance.rs`, 24 x 48 samples of the painted buffer, read only while something is framed). The words turn to "Tapped …" then.

What a person sees of a password: `password ••••`, in the label and in the feed. A field is secret when the tree marks it, or when its name says so in one of several languages. When Usta cannot be sure which field has the focus (after a tap on a point or a button, a Tab, a failed act), the label and the feed say "text" instead of the text; before this step the feed showed whatever was typed. An error that repeats the text is not shown either. For a reference in a web page the rectangle is known only after the tap, because asking for it before would cost a round trip.

The person has the screen (`Live::hold`) after any touch, key, wheel or button for 6 s, after Take over for 60 s. An act waits up to 4 s for it and is then refused; after a touch of the person the agent has to read the screen again, because its references are old. An act that already runs is finished; one that stands in line for the device waits too.

Seen on film with the cursor over it: the demo phone (`cursor-*.mp4`) and the real simulator in Settings, driven through Usta's own tools (`ios-cursor*.mp4`, all in `.ade/runtime/top-tier/live`). Later that day with a real `claude`, attached with `--mcp-config` to a session: over the emulator, the simulator and a web page (`hands-*.mp4` in the same folder; the one of the web page was filmed again without a model, after the cursor had stood still there during a list). Not seen: an agent that runs in the dock itself. On a phone drawn narrower than about 100 points the label is cut to a word.

## The device board, the view (2026-12-22)

`crates/ade-ui/src/board` shows what `ade-board` does. `Desk` (an entity of the cockpit) hears the engine's watch channel and holds the devices, the saved scenarios and the earlier reports; everything that reads a disk or asks for devices runs in the background. `BoardPage` draws one run, going or over; `StartForm` a new one.

What the engine got for it: `Board::stop_lane` (a run with a stopped lane is judged by the others), `archive` (reports are read again after a restart; one of another format is listed with a sentence), `playback` (a film's pictures through `AVAssetReader`, because GPUI plays no films), `BoardView::{start, devices, limit, stop_lane, earlier}`, `Machine::rules` (the demo has a limit and a patience of its own), `Listed::is_on`. A difference is told once, at the first step where it shows, and a target that a scenario sets for one platform is no text difference.

Decisions:
- **The picture of a finished lane** is the last one that was painted; the screen itself goes with the device. While a lane waits it shows the empty body.
- **A film is decoded when Play is pressed**, not before: 15 s are up to 120 pictures and about 90 MB. One film at a time is kept; leaving the page puts it away.
- **All rows scroll sideways through one handle**, so a mark always stands under its lane and the steps stay in sight.
- **A run in the chat** is a trace of the kind `RowKind::Board`: a device act whose platform is `board:<run>`. It never merges with its neighbours, and its state is read from the desk, so it keeps up after the call has returned.
- **Secrets** are typed into hidden fields of the form, go into the order, and are cleared when the run begins or the page is left. A test looks for the text in everything Usta wrote.

- **The film ends at the failure.** It used to go on while the settings were put back, so a dark lane ended in the light. For the same reason a lane keeps the picture from before that moment.

Seen for real through the view (2026-12-22, 18:10): "Buy a ticket" from the project page on a web page, the Pixel 9 Pro emulator (started `-read-only`) and the iPhone 17 Pro simulator, each as it is and dark. Six lanes in 1 min 8 s, live pictures and cursors in all of them, the planted fault caught in both lanes of the emulator, the simulator started by the run and shut down after it, the emulator's theme back. The report of an earlier run was listed again after a restart. A physical phone on the cable is never offered. Stills in `.ade/runtime/top-tier/look/board/real`.

Not seen: a run that a real Claude Code session starts, Take over on a real device from the board, a real window (an unseen one draws only the frames the driver asks for).

Scenes: `--scene board` (six lanes on three demo devices, three at once, the Pixel with large text loses a button) and `--scene board-report`. Both run the real engine on demo devices.

## Less noise, one motion (2026-12-24)

Asked for by the owner after his bookmarks; the brief, the study, the pictures, the films, the looks that were not chosen and the reports are in `.ade/runtime/design-noise/` (local).

- **What was chosen how.** Home and the Team panel were built in three looks each, as real windows. Two designers who had not made them chose from neutral pictures, both the same: Home as the question itself, the quietest team. The others are kept as patches (`variants/home/rejected.patch`, `variants/team/rejected.patch`).
- **The living code stays,** the owner's word on 2026-12-24 after seeing Home and an empty chat with and without it.
- **Counted at 1440x900, before and after** (`bin/noise.py`, groups of coloured cells): a command waits, amber 19 and 5, hues 7 and 2; Home, amber 8 and 4, hues 6 and 2; a crowd of fifteen agents, turquoise 32 and 12, hues 7 and 3; everything done, hues 7 and 4. Eagles in the chat of the demo: 9 and 1.
- **Read by strangers.** Two fresh agents who saw only five pictures named at once what waits and where to answer it. They took the tick of passed checks for "finished" while the agent still worked, and did not understand "2 between them"; both are repaired. They were agents and not people, and one of them had this repository's rules in its context.
- **Reviewed** by two who had not written it, by reading, and looked at again after the repairs: no blocker. What mattered: a button said "Always allow" for less than it granted, "Merged" when there was nothing to merge, the words of a refusal could be lost, Home lost the keyboard after an answer.
- **Speed,** old (`70b60c7`) and new (`dcc1951`) in turns, three times each, load 10 falling to 2, medians in ms: overview with 48 sessions 5.71 and 4.70, under accessibility 11.23 and 8.43; fifteen agents at work 2.66 and 2.04, their replay 1.24 and 0.92; the chat with one new event a frame 1.92 and 1.97, scrolling 1.83 and 1.81; review of 40 files 2.98 and 2.98; the tree with 50,000 commits 2.08 and 1.99. A window at rest is woken 0 times and asks for 0 frames, one with a working agent is woken 50 times in 2 s, as before.
- **Checks:** fmt, clippy of the workspace with `-D warnings`, 2,742 tests, `--smoke`. The last run had four failures, tests that expected the old look (the counter on Home, a toast that is there at once); they were changed and pass.
- **Not done:** no run with the real `claude` on this build, VoiceOver was not tried, nobody looked at it on a second Mac.

## Foundation (2026-12-25)

Stage 1 of the new plan, version 0.5.1 (criteria F-01 to F-17 of `.ade/runtime/super-plan/PROMPT.md`, local): work is not lost, and broken code does not reach people. Built as branches into `beta`, each looked at by somebody who had not written it. What is left open stands in Known issues.

### The check and the release

- 2026-12-25. **One command is the whole check.** `scripts/check.sh` runs fmt, clippy without and with `driver`, every test once and the smoke run, goes on after a failure and writes the commit, the result, the time of each step, the counts of the tests and the size of the build folder to `target/check/<commit>.txt`. With uncommitted changes, or when the tree changes meanwhile, no commit gets a green report.
- 2026-12-24. **A release is made by a tag, not by a push.** Until now every push of code to `beta` went to people as the newest version, and nothing ran the tests. Now `.github/workflows/dmg.yml` builds and publishes only for a tag `v<version>-beta.<number>`; the number is the build number of the app. A push to `beta` publishes nothing. `CLAUDE.md` says how to release and that `beta` is the base of all work.
- 2026-12-25. **Nothing is published without it.** `.github/workflows/check.yml` runs the same script for every pull request into `beta` and after every merge; for a tag `dmg.yml` calls it as a part of itself, and the publishing job waits for the check and for the image. A push that changes documents only starts neither; a pull request is checked always, because the demo reads texts from `.md` files. The image is built for a tag and for a pull request that touches what an image is made of, no longer for each one: a Mac of GitHub is scarce.
- 2026-12-25. Which tag may go out is one script, `scripts/release/tag.sh`, for GitHub and for `scripts/publish.sh`: the version of `Cargo.toml` with a number above that of every release, on a commit of `beta`. A test holds the rule that an installed Usta never sees its own release as newer, with the number and the `Info.plist` that the scripts really make.
- 2026-12-25. A run for a tag is not cancelled by another one. A draft that a stopped run left behind is finished; before, it counted as published.
- 2026-12-25. Caches of GitHub belong to a branch, and only those of `beta` are seen by all. The check after a merge saves what others wrote (registry and built dependencies, not the crates of Usta), pull requests and tags only read it. An image for a tag is built from what the last manual run of `dmg` on `beta` saved, or from nothing.
- The publishing job still runs nothing that was built or downloaded: it takes the image and calls `scripts/release/upload.sh` of the tagged commit.
- 2026-12-25. **What was checked is what goes out.** Both scripts build in `target` of their own copy, whatever `CARGO_TARGET_DIR` says: a shared folder gave a red copy the green result of another one, and an image the program of an older build. `publish.sh` looks at the commit and at the files again after the image is made. `tag.sh` asks GitHub which commit the tag names there, and it is asked a second time right before the upload: a tag that waited for its Mac while a newer one went out is not made the latest. A run in which no test ran is red.
- 2026-12-25. **The full check on GitHub's Mac.** The first one (run 51679697925) had 2 948 tests passed and 6 failed, all green on the Mac at hand. Two asked too much of the machine, one had a race, and four of the six fell over one property of that Mac:
  - **It stretches short sleeps.** macOS puts timers together to wake up less often, and on the virtual Mac of GitHub 15 ms took 81 at the median and 136 at worst (19 and 32 here). So a phone that waits 16 ms for its next picture waited 150, and a screen that moved every 15 ms looked still. `taskpolicy` with the best tiers changed nothing. With `kern.timer.coalescing_enabled=0` the same sleep took 17 ms, and the finger on the same machine went from a p95 of 151 to 166 ms down to 39. The workflow sets it before the check; no limit of a test was touched.
  - `quiet`, four tests with windows of 60 to 200 ms, are `sharp_…` now as well: beside hundreds of neighbours they measured them.
  - `watch::a_long_burst…` had a race of its own besides. It counted the reports after its last write and wanted one more, but the report that carried the last write could already be in. It types until a burst without a pause has been reported twice, then waits until a report has seen the last words.
  - `limit` wanted 8 GB and 4 cores; there are 7 GB and 3. It compares with what `sysctl` says now.
  - `canvas`: a surface of 1206 by 2622 takes 12 753 408 bytes there and 12 763 136 here, where memory is rounded up to 16 KB. A frame of AXe is as long as a pixel buffer over such a surface, so the test asks CoreVideo on the same Mac.
- A check of `beta` is not cancelled by the next merge any more: no run lived long enough to save the cache of dependencies.
- GitHub sometimes finds no Mac for 15 minutes and drops the job ("not acquired by Runner"). It says nothing of the code; `gh run rerun` asks again.
- 2026-12-25. Run 51697257449 (`cace815c`): the six passed. The run itself was red on one other test, `journal::the_last_line_before_a_crash_is_written` (3 112 passed, 1 failed), which is about the end of the log that was repaired after that commit (The journal below). Run 51710522808 is green from end to end.

### Signed and checked by Apple

- 2026-12-25. **Releases are signed and notarized** (`scripts/release/{identity,sign,notes,keychain}.sh`). `publish.sh` takes the Developer ID and the profile `usta-notary` from the keychain of the Mac it runs on; the app gets the hardened runtime, the time of Apple and its ticket, then the image does. `image.sh` opens the finished image and refuses it when any of these is missing. The page of a release says what macOS will really say (`notes.sh` looks at the image).
- GitHub signs only when the secrets are there; without them it checks and builds, but publishes nothing, so nobody gets an unsigned image over a signed one.
- The entitlements are what a terminal needs for the programs inside it: Apple events, the microphone, the camera. No library validation is turned off and nothing may write code at run time.
- `Info.plist` had no word on why a program asks for the microphone, the camera or a folder: macOS refuses the microphone and the camera without a word then.
- 2026-12-25. Two tests of New session started the real `claude` of this Mac on every run, because they gave their window no agent of their own; on GitHub, where there is none, they failed. Every window of a test now has a shell that knows no agents (`tests/fixtures/shell-without-agents`), `new_session_task::a_test_never_starts_the_agent_of_this_mac` holds it.
- 2026-12-25. **GitHub checks and builds, a Mac with the key only signs.** `check.sh` takes a part (`lint`, `crates`, `window`), and GitHub runs the three at once for every branch `super/**`; a quick look on Linux (form, words, drawings) stands before them. `again.yml` asks again for a job that GitHub gave no Mac within 15 minutes, up to five times. A tag builds the image on GitHub and is not checked a second time when its commit has a green check already.
- `bundle-macos.sh` builds the app and hands it to `release/wrap.sh`, which signs it and makes the disk image. `release/finish.sh` takes the image GitHub made for the tag, wraps the app anew with the signature, has Apple check it and publishes it; it refuses without a green check of that commit.
- The secrets for signing live in the environment `release`, open to tags `v*` only: a job of a branch cannot read them.
- A driven run believes its screen is at least 2560×1600 (`offscreen/spacious.rs`). GPUI cuts a new window to the visible part of the display, so on the small screen of GitHub a picture of 1440×900 came out as 1024×674. The scale is still the one of the real screen: pictures from GitHub are @1x.
- 2026-12-25. **A last message was told twice on a busy Mac.** A hook that came late found the end of the turn already in the transcript; the message was told before the command it follows, and once more at `Stop`. What was told since the last prompt is not told again (`said_since_the_prompt`). Found by GitHub, held by `transcript::a_last_message_that_was_read_before_a_late_hook_is_told_once`.

### Parts that are not ready

- 2026-12-25. **A door for parts that are not ready.** `closed::Part::{Code, Links, Host}` and `is_open()`. In a release `Code` and `Links` are shut, in debug builds and tests they are open; `Host` is shut everywhere and opens with `USTA_HOST=1`. Whoever makes something visible for such a part names it in `Part::behind`: its actions (`"usta::OpenCode"`) disappear from the palette, the menu bar and the keys by themselves, its element ids (`marks`) are looked for by the test. What it draws itself asks `is_open()`.
- The test `closed.rs` opens the window as a release does (`as_in_a_release`) and walks past Home with the sidebar, a session, Settings and the palette. Opening a part for people is one line in `is_open`.
- `free_space` stands once, in `ade-core/src/disk.rs`. `quit::blocker`, `EventBus::publish_handoff`, `DemoFeed::with_config`, `Cockpit::shows_project` and three ids nobody used are gone.

### Tests

- 2026-12-24. **One test binary per crate.** 342 test binaries became 27: `crates/<crate>/tests/all/main.rs` with modules, helpers compiled once. Apart stay `perf`, `live` of `ade-devices` and the four device tests with their own `main`. Compared by name: none of the 2 824 tests is lost, 3 are new. The full check (fmt, clippy with and without `driver`, all tests, smoke) from an empty build folder on the M4 Pro: 1 526 s before, 405 s after.
- 2026-12-24. **The thrifty profile is the usual one.** `[profile.dev]` has no debug information and strips symbols; `[profile.debugger]` brings line tables back. A full check leaves 3.4 GB, with incremental builds 6.8 GB, and after two hours of edits the incremental state alone was 4.7 GB of 10 GB. With a worktree for every agent the space runs out first, so it is off; `CARGO_INCREMENTAL=1` brings it back: an edit in `ade-ui` is in its test binary after 11 s instead of 17 s and through clippy after 3.3 s instead of 7.3 s. Dependencies are built with `opt-level = 1`: 23 s more once, and the 803 window tests take 48 s instead of 94 s.
- 2026-12-24. Tests of one crate share a process now. What was global was taken apart: `time::hold` holds the clock of its thread, `time::hold_for_all` that of the process (`--scene`); a test that has to change the whole process starts itself again alone (`own_process.rs`); every window test uses the isolated git configuration.
- 2026-12-24. `changes_answers::the_button_becomes_its_own_answer_on_the_same_place` waited for two commits where the third is its own, so it passed only when it looked before the history was read again.
- 2026-12-25. **A test window is closed with its test.** The test macro of GPUI 0.3.0 never frees the context of a window (`VisualTestContext::into_mut`), so the shell of every test stayed until the process ended, with its terminals, file watchers and databases. One process for 803 tests held 7 739 open files and 1.3 GB and died at the limit of 256 that macOS gives a terminal. Now `closes_with_the_test` ends it with the test: 547 files and 600 MB at most.
- 2026-12-25. **Usta raises its own limit of open files** to 10 240 at start (`allow_many_files`), and so do the test binaries of `ade-ui` and `ade-devices`. An app started from Finder gets 256; a project with a terminal and its two watchers takes 20 to 50 of them.
- The paths of the tests in older entries (`crates/<crate>/tests/<file>.rs`) are `crates/<crate>/tests/all/<file>.rs` now.
- 2026-12-25. **Test programs are known to macOS before they start.** macOS looks at every new executable file before it first runs, one after another, about 0.65 s each: 14 fresh scripts at once took up to 9 s, 60 of them under load up to 39 s, links to one known script 0.05 s. The stand-in agent, the hooks of git and the stand-in shells of the tests are now links to one script that reads what it does from a file beside it (`tests/shared/script.rs`). The window tests take 39 s instead of 84 s.
- 2026-12-25. **The tests that failed now and then have a cause each.** `after_the_merge` and `meanwhile` (`ade-git`), a fault of the app: a command that a shell starts with `&` has its interrupt signal switched off, and everything it starts inherits that. When Usta or its tests ran so, git did not end when Usta stopped it: its hook died, git went on, took the merge for refused and wrote its state, or removed the state of a merge somebody else had begun. Seen within 1.4 s without any load. Git gets a working interrupt from Usta now. The limit of those merges also ran by the clock, 2 s from the start of `git merge`; `Limit` can be ended by whoever holds it, and the tests end it when their part is done. `composer_queue` (`ade-ui`): the stand-in agent was a new script in every test, macOS looks at new programs one after another, and the test gave up after 20 s. It is one known script now, and an echo of the agent is waited for instead of 300 ms.
- 2026-12-25. **Why `e2e::a_denied_edit_never_reaches_the_file` failed now and then.** Once in 30 to 120 runs the card arrived while the test moved its clock and was looked at in the same instant: it stood in its place and was still clear, because a card fades in. 100 ms of the test's clock later it was there. The test lets the clock go on until the card is seen. Its other failure, 20 s without a word from the agent, was seen once and never again, so its cause is not proved. The likely one is macOS looking at two new programs, the stand-in agent and the hook, which took up to 39 s under load elsewhere: the agent is a known script now, the hook is looked at before the clock starts, and the limit is 120 s.
- 2026-12-25. **A locked index was not always told first.** `commit_seen` found the lock only when git had something to refresh, that is when a file was as young as the index. With older files the person read "changed meanwhile" instead of "git is busy". `update-index --force-write-index` asks for the lock every time.
- 2026-12-25. Limits in tests stand for a hang (60 to 120 s) or for the thing they are named after: less than the first wait of the hook, less than the life of the helper, at least three answers while a hundred megabytes are read. `web_live` finds the profile of its own browser by the process and not by what is new in the shared temporary folder.
- 2026-12-25. What a limit says about speed is held by tests of its own: `sharp_…`, ignored in the shared run, one at a time at the end of `scripts/check.sh`. Three seconds for an Usta that hangs, one second for an answer, two for a silent shell.
- **The tests of the pasteboard start their reader once before they count** (`ade-ui/tests/all/pasteboard.rs`). macOS checks a program that was just written when it starts for the first time; with sixty new files at once that took 20 to 38 s (F-03), and the reader has 10 s to start. In the app the reader is the program that already runs, so the limit stays. The source that hangs in these tests now hangs in its own answer, and a test waits until its promise can be seen: once, at a load of 130, a reader left after 2 ms instead of waiting. Why is not known, 96 tries at a load of 170 to 280 did not show it again; the test now tells how it ended and what the pasteboard counted.

### Hearing the agents

- 2026-12-25. **The bridge raises itself (F-05).** `supervisor::keep_up` watches the three parts (door, engine, proofs). A part that ended or panicked begins again at once, then after 0.2, 0.4 … 30 s while it keeps falling (the door at most 1 s, because a guard waits 2 s for it). What a part knew lies outside its task, so sessions, open cards and running rows survive; only the one message it fell on is lost. The port stays bound the whole time.
- The bans no longer ask the engine: `guards.rs` learns who orchestrates straight from the bus (`EventBus::listen`, called in `publish` itself) and answers in the endpoint. The engine only draws the row. A guard waits for a fact from the engine for 0.5 s at most.
- Every question of a hook has a number, `X-Usta-Ask`. The engine knows a question that comes again and keeps its card, and the row of a card is derived from the number, so the next Usta draws it on the same row. The hook repeats itself when it reached nobody (every 0.2 s: a question 60 s, a guard 2 s, a note 1 s) and lets go at once when Usta was quit, because then the address is gone.
- The window follows `Bridge::falls()`. Falls less than a minute apart are one series and one line; it can be put away and comes back only with the next series.
- To drop a part in a test there is a door that exists only in the unit tests of the crate (`Incoming::Fall`).
- macOS checks a script it has never seen before its first run, one script after another: 0.6 s each, and 4 to 5 s for the first one while other builds run (measured with 1, 4 and 12 new scripts). The first hook after an update paid for that. Usta now runs a freshly written script once by itself. How the tests deal with it stands under Tests.
- 2026-12-25. **After the two reviews of F-05.** The number of a question counts together with the tool and its whole input (`visit.rs`): the same number with another command is another card with a row of its own.
- The address is announced after the history is read (`Bridge::start_unannounced`, `Address::announce`), so a hook that waited for the next Usta meets one that knows its sessions. A guard waits up to 1 s for a session it does not know, but only when the call would be forbidden to a leading session; if the session stays unknown, the call passes and the journal says so.
- The key is checked before a body is read. A connection has 0.5 s to show it, and no more than 1,024 may be without it: the next one puts out the oldest, but nobody before he had 50 ms (`server/gate.rs`). Of 50,928 real keys 99.9 % came within 17 ms and the last after 50 ms. Who has shown the key counts no more, so strangers cannot take a place from an agent. A call over 64 MiB is refused instead of passed. `/alive` answers only to the key.
- Only `questions` and our `answers` go back to Claude Code. Two questions with the same text are answered in the terminal, because the answers are kept by their text.
- The supervisor asks the engine every 5 s whether it is there and raises it after three silent looks; a session counts as silent when one message has held it that long. The checks after a turn are watched as well: a panic there ends the turn as "not checked".
- Every 5 s Usta compares `bridge/endpoint` and `bridge/pass` with what it wrote. A file that is gone is put back once. A changed one is only told, two programs could go on writing for ever; the line stays until the person takes it away.
- A hook that waited in vain for a gone Usta notes it for 30 s (`endpoint.gone-<mode>`), so the next calls take one look instead of 2 s, 1 s or 60 s.
- For the host: after a start all sessions with living agents have to be read, not the last 48, or the ban does not know them.
- 2026-12-25. **A guard that got no answer from a living Usta refuses the call** ("Usta could not finish checking this call. Do the same once more"): the way broke off, or the answer did not come within 2 s and `/alive` still answers or hangs up. Before, any program that could disturb the connection let a forbidden call pass, and so did a very busy Mac.
- When Usta is really gone the call goes on, as before. When Usta is frozen (`/alive` is reached and says nothing for 1 s) `endpoint.stalled` rests the guards for 30 s, as before.
- Nobody is held for ever: `endpoint.unheard` keeps the last loss and the seconds of silence so far, any hook that gets an answer removes it. After 60 s without a single answer the calls go on. A gap between two losses counts for 20 s at most, one of more than 10 minutes begins anew: two losses an hour apart are no silence, and an agent that comes back slowly is still not held for ever. This is needed because a frozen Usta is not reached at all any more once 128 calls wait at its door.
- Whenever the guards rested, the window says from when until when, and the line stays until the person takes it away. The script writes the times into `endpoint.rested`, `rested.rs` reads it together with the address every 5 s; the journal has them too.
- A `PreToolUse` that Usta cannot read (half of an emoji in the text of an edit) is refused, before it passed in silence.
- `curl` is called with `-q --noproxy '*'`: with `http_proxy` in the environment of the agent, or a proxy in `~/.curlrc`, the key and what every call says went to the proxy. The tools (`tools.rs`) speak through a socket of their own and never read those.
- Up to 1,024 connections may be without the key (`server/gate.rs`), nobody is put out before he had 50 ms. Whoever is put out is cut off without a goodbye (`set_zero_linger`): a polite end leaves the pair of ports taken for 30 s, and 900 strangers who come back at once used up all 16,384 of them.
- 2026-12-25. **Every session has a queue of its own (F-06).** `engine/switchboard.rs` only hands out, `engine/room.rs` holds one session with its queue and its worker. The order inside a session is the order of arrival: a new worker begins only when the last one has put the session down. An ended session has no queue; a late word opens one again with everything the session knew.
- Measured (`slow_one::nineteen_sessions_do_not_wait_for_the_disk_of_the_twentieth`): 20 sessions, the transcript of one of them, a named pipe, is not read for 5 s. The 95th percentile of an answer to the other nineteen, three runs each: 804 to 806 ms with one queue, 4.5 to 5.7 ms with a queue of their own (4.3 to 5.8 ms without the stuck one).
- A worker is watched like the other parts of the bridge. A session that keeps falling pauses alone, the others hear nothing of it.
- What sessions share: who orchestrates (`guards.rs`, told by the bus in `publish`), who is at work (counted when a message is handed out, so going back sees a session whose prompt is still in its queue), the proofs (they hear the bus through a queue that loses nothing, before that it was the broadcast that may skip). Limits, crew and checks belong to one session and need no lock.
- `/alive` with a session asks the queue of that session, so a question of a session that is stuck goes back to its terminal and the others keep their cards.
- `EventBus::queue(wanted)` is a queue for one listener that never lags. The engine and the proofs use it.
- 2026-12-25. `AskUserQuestion` goes through the `PermissionRequest` hook like every other request; the group on `PreToolUse` that hid the question from the terminal is taken out of the project settings. `Health` is exact now: a group of ours that is no longer wanted makes the hooks outdated, so every project is brought up to date when Usta opens.
- When the hook of a question goes away without an answer, somebody answered in the terminal or on the phone, or pressed Escape. The card stays as it is for a second and takes the answer from `PostToolUse`; only when nothing comes does it point to the terminal.
- Seen live on Claude Code 2.1.358 with Haiku, one session: answered on the card, answered in the terminal, Escape, in `auto` mode, two questions with several choices. The recording is `crates/ade-bridge/tests/fixtures/questions.jsonl`. Not seen: the phone itself, only that Claude Code sent it the question (paper N-01).

### A question in the terminal

- 2026-12-25. **A question is known by its shape (F-16).** `terminal/choice.rs` reads the screen: below the last rule, or inside a box, stands a list with one pointer and a line that begins beside it. A prompt between two rules, or in a box, is a prompt, also with a list typed into it. The words "esc to cancel" and "enter to confirm" below the last rule decide before anything else, because a menu may stand in the place of the prompt.
- The person is called when the same question stands for 3 s, or 10 s while the agent is at work, and it is not on the screen before them, no card covers it and no trouble is told. The window tells the engine (`UserReply::AsksInTerminal`), so Home, the sounds and the count of those who wait follow by themselves. The question is compared, not the screen: the snow and the animal of Claude Code move all the time.
- A terminal nobody draws told of its output only once, until it was drawn again. Every look now takes that word back (`waits_for_more`), so a session in the background is looked at too, at most twice a second and only while it prints.
- A menu the person opened, like `/config`, counts as a question once they look away from it.
- Without any rule in sight, in a low terminal or under a long question, a list within the last rows of the screen is a question too. Not known that way: `/theme`, whose preview follows the list.
- The name of a session (`/rename`) stands in the upper rule of the prompt and eats it up in a narrow window: at 30 columns nothing of it is left but one sign at the end. A line that ends in a rule and is as long as a full one counts as a rule.
- A screen that is neither (less, vim, `/help`) calls nobody. If the terminal has shown its prompt before and does not show it now, nothing is typed into it either.
- `crates/ade-ui/tests/fixtures/cli-screens`: 38 screens of Claude Code 2.1.351 and 2.1.358 recorded live and cleaned, and composed ones, which say so in their names. The test `no_word_of_the_screen_is_needed` replaces every Latin letter and expects the same reading. A new version of Claude Code is looked at by adding its screens there.
- Not recorded, only composed: the question about trust, the menu of the limit, the boxes of the 1.0 versions.

### Nothing said is lost

- 2026-12-25. **The recorder has a queue of its own (F-10).** `EventBus::record()` never skips, before that the recorder heard the broadcast and lost what came beyond 8,192 events. `spawn_recorder` takes this queue, a subscription does not fit any more.
- What waits for the disk is bounded by bytes, not by count: 256 MiB (`MAX_BYTES`). A line that changes while it waits takes its first place with its last state, so a message that grows piece by piece is one line. The end of a session or a project is a border nothing crosses. Beyond the bound the oldest lines of chats go.
- **What waits for the disk, after the review of F-10.** Beyond the bound only lines of a chat are lost, a session and a project never: they are put aside, in their last state, and written first (`backlog.rs`, `put_aside`). If the store refuses a session itself five times, its chat says so, and the same row says so when it came again after all.
- A line that was lost, for want of room or because the store refused it five times, is counted per chat. Once the store writes again the chat gets one row, "A part of this chat is not saved", with the number; it is saved too. A line that comes again is taken off the count.
- Measured with 100,000 lines of 300 letters published in 0.5 s while another connection holds the database for 1.5 s and then again and again: all are written, the process peaks at 132 MB.
- The answer of a person hears no `Lagged` either: the engine has its own queue since F-06, a test presses Allow while the engine is down and lets 5,000 events pass.
- Before Usta quits it waits up to 1 s until every session has worked through what the bridge had accepted (`Bridge::ending`), then the recorder writes it down. A session that is stuck longer loses what waits in its queue; the journal says so.
- Quitting asks when the disk refuses, and also when the recorder is more than 4,096 events behind a healthy disk. It counts lines of chats, not every event. Not covered: events that still wait when the store does not write within the attempts at the end; they are named in the journal only.
- `Recorder::writes()` gives the window a handle to the recorder: `unsaved()` for the question at quitting, `flush()` for the reading after a lag. That reading comes at once and, when the recorder is behind, once more after everything was written, so a card at the end of a burst reaches the screen.
- After the review of F-06: who is at work in the same folder is counted right before the files go back, not when the wish is handed out. A session that fell leaves one row in its chat, "Usta missed a moment of this chat", and while it is silent the window says that one of the agents is not heard, not that all are heard again.

### The history on disk

- 2026-12-25. **A copy before every update of the store.** `Store::open` copies the database with SQLite's backup API into `copies/` beside it, before the first migration and only when there is one. A copy is called `usta-v<schema>-<UTC time>.db`; the three last ones are kept, and nothing else in the folders is counted or touched, also not the copies a person made. Without a copy no migration begins (`StoreError::NotCopied`): no room and "could not be copied" have their own words, and Usta tries again by itself. Before the room is measured, what a kill left of a copy is removed, and a last copy that equals the store is enough: both are compared page by page, without a second copy. An update that fails again and again does not push the older copies out. Only names that Usta gives itself are ever deleted, and the rights of a `copies` folder somebody else made are left alone.
- 2026-12-25. All migrations of one start are one transaction now. A kill in the middle leaves the old schema, never one in between; a test kills a process with half an update on the disk.
- 2026-12-25. **The way back.** An older Usta that meets a newer schema looks for the newest copy it can read (`way_back`), counts what is in it and what was begun or went on since, and `go_back` puts the newer file aside under its day, as "Start a new history" does. `quick_check` passes over a hurt copy, the next older one is offered. The copy is migrated and checked before anything is moved, room is looked for first, and whatever stops it leaves everything in its place and no half made file. A copy dated in the future counts as older than one of today: the clock was set back. This works from this version on: 0.5.0 and older do not know the folder.
- 2026-12-25. The database, its `-wal` and `-shm` and the copies have the mode 600, the data folder 700 (`ade_core::disk`). A folder given with `--data` is closed only when Usta made it: it may be a folder of others.
- 2026-12-25. A deleted session stays in the copies until they are replaced, and the question says so. Deleting it there too would mean to write into the one file that is kept so that nothing writes into it.
- 2026-12-25. **Store schema 10.** `sessions.packed_at`, `sessions.freed`, `trace_events.runs_git`, an index over `parent_id`, one over the landmarks of a session (prompts, agents, letters, device steps) and one over its edits and checks. **A payload may be packed, so no SQL looks into it**: it is read through `Details`; the test `no_sql_looks_into_details_that_may_be_packed` reads every SQL text in the sources. A search over the words of a chat meets the same rule. 0.5.0 and older do not open it and do not know of the copy that was made before the update.
- 2026-12-25. **Old details are packed** (`store/details.rs`). Measured on a real store of 10 MB, 8 sessions and 2 113 events: the payload of commands and tool calls is 94 % of all details, and the 1 341 events of 512 bytes and more hold 97.5 %. So exactly those are packed, each by itself: 7.9 MB become 3.5 MB, the file goes from 10.1 to 5.5 MB. Packing 64 events together would save another sixth and make every page slower to read. It begins 20 s after the start, 64 events in a transaction (at most 18 ms), a pause of 50 ms between them, and again every day; a kill in the middle loses nothing (a test kills a process). When a tenth of the file is free, `VACUUM` gives it back; that is looked at 20 s after every start and every day, and what packing freed is written down (`sessions.freed`), so a quit in the middle does not lose it.
- 2026-12-25. **A chat is read page by page** (`store/pages.rs`, `cockpit/pages.rs`, `session/pages.rs`). A page is 300 events, up to 600, and begins at a message of the person, else at one of the agent, so no row is cut in two. An agent that has a step on the page comes whole, with every step, so its counts are right. Beside the page the opening reads what other places count: every agent, report and letter of the session and the last 3 000 steps for Team, the last 200 device steps and 200 checks for Preview, the last 2 000 edits for Changes without git, the last 200 messages of the person for ↑. A made up session of 20 000 events, 98 MB, dev build: all of it 148 ms, its last page 12 ms, a page before it 2 ms, and the window has 320 events to lay out instead of 20 000.
- 2026-12-25. The page before is read when fewer than 24 rows are above the view. The rows come in above, and the text does not move under the reader; a test scrolls through a whole chat and compares every frame. While the scroll bar is held nothing is read. Home goes to the very beginning, a click on an agent in Team or on a redrawn drawing reads back to its place. Rows read back by hand are not cut away again when new ones arrive.
- 2026-12-25. **What an earlier run left open stays closed when it is read back**: a card or a running command stands as it is only when it began in this run of Usta and its session is active (`CockpitState::as_it_stands`); everything older is settled, on a page and after a lag alike.
- 2026-12-25. **Leaving does not wait for `VACUUM`** (`store/hurry.rs`). It holds the only lock of the store, seconds on a large one, and leaving gives the last lines three. `Store::tidies_no_more` interrupts the running one (`sqlite3_interrupt`, only while it is the long work that runs, never a write of the recorder) and lets no other begin; `sessions.freed` keeps what is still to be given back for the next start. Measured on 400 MB: while SQLite builds the new file an interruption takes effect mostly within 13 ms (of 13 on a loaded Mac two took 0.1 s and one 0.6 s); the second part, writing back, cannot be interrupted and held the lock for up to 1.4 s. It grows with what stays in the store, so above 500 MB of living data nothing is vacuumed any more: SQLite uses the free pages again, the file only does not shrink.
- 2026-12-25. **The queue of the store is written twice on the way out, and both are needed.** The first write is what leaving waits for; a scenario gives the devices back for up to 16 s after it and agents go on talking, so the last step writes once more what came since. An empty write costs nothing. Only closing the open requests is remembered and done once.

### The journal

- 2026-12-25. **A journal in a file** (`ade_core::journal`). Until now everything went to stderr, which nobody sees when the app is opened from Applications. `usta.log` is at most 2 MB, four older ones stay beside it (`usta.1.log` … `usta.4.log`), 10 MB in all; files 600, folder 700. `--demo`, `--smoke`, `--gallery` and tests write nothing. Own crates from INFO on, others from WARN on. It lives in `ade-core`, because the host process will need the same one.
- 2026-12-25. Who logs never waits for the disk: a line goes into a queue of 4 096 and a thread writes it. What came too fast is counted, not waited for ("5904 lines before this one … are left out"); the same line again and again becomes one line with a number.
- 2026-12-25. Whatever ends Usta, the end of the log is written: the panic hook waits for the queue and adds the thread, the place and the stack; SIGSEGV, SIGBUS, SIGILL, SIGABRT, SIGFPE and SIGTRAP wait up to 300 ms, write `Usta was ended by signal 11` and then have their usual effect, so macOS still makes its report. SIGKILL cannot be heard: the log then ends without `Usta quits`. The handler writes into one descriptor that belongs to it from the start and leads either to the log or to `/dev/null` (`dup2`), so it can never meet a file somebody else opened. Before that it could: a security review broke an SQLite file with a full disk and a signal.
- 2026-12-25. **What the log promises at a crash: the last 64 lines** (`journal/tail.rs`), each up to 1 KB, whatever else waits. The writer has a thread of its own, and on a loaded Mac it did not get the processor in the 300 ms the signal handler waits: a queue of 3 000 lines ended with line 461. So the thread that dies writes them itself: every line is cleaned by whoever writes it down, a copy of the last 64 lies in fixed memory, and the handler puts there what the writer has not, after a line with the number of those that are missing. No lock, no allocation. A line that found no place in the queue of 4 096 is there too; the telling ends with the lines that were there when it began; a second thread that crashes waits up to 2 s until the first has finished. A line longer than 1 KB is cut there, and when Usta goes on the writer still puts down the whole one; a panic therefore names the offsets before the frames. The same at a panic and at a quit, when the usual wait was not enough. A queue of 3 000 lines and a crash, 8 busy processes per core, load 130 to 190: before 124 of 140 runs lost the end, now 0 of 200 (each run is three crashes). Tried and not enough: leaving the older lines out (11 of 100 lost), and a higher class for the writer (7 of 200).
- 2026-12-25. **Nothing of the person is handed to the journal.** A field is written only when its name is known: `error`, `why`, `reason` and their like go through the cleaning, `kind` and what Usta names itself stay, numbers and ids stay, everything else is `…`. A fault of git goes in short (`GitError::in_short`: `Command worktree`, `BranchExists`). The test `no_call_hands_free_text_to_the_journal` reads every call in the sources: always `tracing::warn!(…)` and never through `use`, `log::` or `event!`, fixed words, known names; `kind` comes only from `in_short()` or an enum, and the four calls of `journal::begin`, `tell` and `end` are listed word for word. A new way to write a value into the log is a new line in that test. The panic of a library keeps the words of Rust itself ("index out of bounds: the len is 1 but the index is 7") and loses the rest.
- 2026-12-25. **What is cleaned, in one place** (`ade_core::veil`, moved there from `ade-ui/src/trouble/report.rs`): `scrubbed_lines` for what is copied into a report, `noted` for a line of the journal, `panicked` for a panic. It cuts instead of picking: a line to 4 KB first, and after the name of a secret, `Bearer`, `Cookie` or a path nothing of the line is left. The 69 lines of the security review are a test for all three. What no cleaning can know is a sentence of the person; that is why it is not handed over.
- 2026-12-25. Two processes on one folder keep to the same pages (a lock while a page is turned, and each looks whether the file is still the same). A link in the place of `usta.log` is not followed, the folder is closed. A disk that takes no more lines: the log goes on when there is room and says how many are missing. `--data <file>` writes into `usta-logs/` beside it, a name nobody else has.
- 2026-12-25. A release build keeps the names of its functions (nothing strips them), so a panic in it names who called whom, without lines: `<Cockpit>::open_the_session`, `<Cockpit>::click`. Tried with a small program and the release profile.
- 2026-12-25. A dev build has no symbols (`strip = "symbols"`), so its stack has only offsets. The line `from the start of the program: 0x…` stands in every stack; `atos -o Usta.app/Contents/MacOS/ade-ui -l 0x0 <offset>` reads it with the same build.

### Worktrees

- 2026-12-25. **A worktree goes only when nothing in it is lost** (`ade-git/src/only_here/`, `collect.rs`). One function decides whose an ignored file is (`Sieve::is_replaceable`): what a build makes or fetches (`only_here/made.rs`), what Usta brought and nobody touched since (`only_here/brought.rs`), what the project folder has with the same bytes. Everything unknown belongs to a person. A repository inside counts as one thing.
- A build folder is known by its name only where git itself ignores it (`target`, `build`, `dist`). Inside a folder of a person only names that can mean nothing else are skipped (`node_modules`, `.venv`, `__pycache__`), so `data/out/results.csv` is his. `out` and `vendor` belong to him too unless a sign of their tool stands beside them (`next.config.*`, `composer.json`, `go.mod`, `Gemfile`). The question names in one line which build folders are deleted. A repository inside a build folder, at whatever depth the folder lies, holds the worktree when it has work nobody else has: not committed, or on no branch and no tag of a server.
- **A free worktree is not taken again when that would cost a file** (`recycle::would_lose`): an edit git was told not to see, an ignored file where the next branch brings one of the same name, a new `.gitignore` that hides files of a person. The next session gets another worktree, or the words that none is free and why (`GitError::PoolKeeps`), which stay on the page as long as it is so.
- A worktree with a hidden edit stays with its session (`Slot::keeps_only_saved_work`), so the session can come back to it.
- A folder of the pool without `.git` is shown with its files like a worktree. It goes by itself only when everything in it stands in the project with the same bytes.
- The points to go back to move with the patches into the project (`checkpoint/heirs.rs`), where they live out their seven days.
- What Usta clones into a new worktree is written down beside the lease, `slot-N.brought.json`: the folder and the moments before and after the copying. A file whose `ctime` lies between them is untouched since. A clone keeps the birth and the modification time of its source, so neither of those would tell. N-09 adds its files with their hashes to the same record.
- Before it looks, Usta takes its hooks out of an unused worktree. What is left in `.claude/settings.local.json` then (a permission the person gave for good) is the person's.
- Files moved out lie in `kept/<branch> <date>` beside the worktrees and stand on the Worktrees tab under Moved out as long as they exist. They are renamed, not copied; a worktree inside one is repaired by git.
- An answer counts only for what the person saw: when the list is another one by then, nothing is removed.
- An edit hidden with `assume-unchanged` or `skip-worktree` keeps a worktree like any other edit. The patches kept for an undo outlive the worktree: they move to `.git/usta/reverted` of the project.

### Merges

- 2026-12-25. **Two guards around `git merge`** (`ade-git/src/join/`), F-12: a merge could be made although somebody had put the server's files back a moment before, and a file that git ignores could be overwritten in a gap of milliseconds. Git still makes the merge, with every setting, hook, filter and signature of the person, in a process of its own that ends the merge also when Usta is gone.
  - **Before it: the names are taken** (`reserve.rs`). Where the merge brings a new file and nothing stands, Usta makes an empty folder nobody can write into. Whoever wants to write a file there gets an error instead of losing it later; git takes an empty folder away itself and creates the file only where nothing is. `git merge --no-overwrite-ignore` does not help: outside of a fast-forward it has no effect (tried on 2.52 and Apple's 2.50).
  - **Behind it: a last look** (`gate.sh`). Git runs with `core.hooksPath` on links to one script that hands every hook on to the one of the project. On `reference-transaction` the script takes `index.lock`, looks whether the merge still stands in the index and in the folder, and lets the branch move or not. The lock goes when the branch has moved. A script and not Usta itself, because it has to work when Usta is gone; one script that stays, because macOS checks every new program for a while.
  - **Back in one step** (`back.sh`): under one `index.lock`, on a copy of the index that is put in place at the end. Files that come back are written by `checkout-index` without `--force`.
- **Tried and left:** a merge in a temporary worktree (the hooks of a project live from what git does not carry: Husky's silently do not run there, `node_modules` is missing); a commit made by Usta itself (loses `branch.<name>.mergeOptions`, and half a merge stays when Usta ends while a check runs); `git merge --no-commit` (writes over ignored files, loses `--signoff`, runs none of the hooks).
  - **An empty `MERGE_HEAD`** is what a git killed between opening and writing it leaves. Usta moves it aside, waits up to 5 s for whoever may be writing it, and gives it back when words come. Without this every later merge said that a merge is unfinished.
  - **The first check tells itself that the merge has come** (`usta/gate/came`). When a merge came and went between two looks of Usta, she waited for the end of the check, up to ten minutes.
- Every experiment of the review is a test (`merge_tries.rs`), and a merge is compared with the one `git merge` makes (`merged_like_git.rs`).
- 2026-12-25. **Two failures of the full check, both of the product** (`ade-git`).
  - **A look at the index held it.** `git write-tree` takes `index.lock` for a moment, and Usta asked it right when somebody took the merge back and went on working: their `git add` was refused. Usta asks a copy of the index now (`undo.rs`, `staged`).
  - **A stopped git left its locks.** Usta killed git at once (SIGKILL) when somebody else changed the repository, and git had no time to take its locks away: `HEAD.lock` and `refs/heads/main.lock` stayed when that was while the branch moved, and every later merge, commit and switch was refused until somebody deleted them by hand. Now git alone hears SIGINT first and cleans up after itself, then what it started hears it, and only what does not end in time is killed (`limit.rs`, `stop`).
  - **What is left all the same goes** (`leftover.rs`): a lock of this worktree or of its branch, when it was born during the merge, belongs to the person, stands unchanged for two seconds, no program has it open, and no git has its folder in any worktree of the project (asked from macOS; a git whose folder cannot be read counts as one that works). Usta waits up to 5 s for that.
  - **A check that refuses wrote over the merge of somebody else.** Git answers a refusal of `pre-merge-commit` or `commit-msg` by writing `MERGE_HEAD` anew. When somebody had begun a merge of their own a moment before and Usta had not looked yet, their `MERGE_HEAD` named the wrong commit. The gate (`join/gate.sh`) now looks after every check: another merge stands, so git is stopped before it writes. For that it runs the check as a child and not in its own place; a hook that looks at its parent sees the gate there.
  - **A merge stopped while git wrote files left half of them.** The time limit did not look whether git was writing. It waits now until the index is free again (up to 60 s), so there is either nothing or a whole merge that can be taken back. Just before the stop git stands still once for 2 ms (SIGSTOP), so it cannot begin to write between the look and the stop; a git that writes is never held.
  - A lock older than the merge, or of a git that lives, is left alone and named: "Something else works with git here".

### Quitting

- 2026-12-25. **The system asks before it ends Usta** (`ade-ui/src/quit/`). GPUI has no `applicationShouldTerminate:`, so `quit/native.rs` adds it to the delegate class of GPUI before the app runs (`class_addMethod`; a test holds that ours is the one that answers). A quit that carries no Apple event is one of Usta itself and goes at once: GPUI sends it from a block of the main queue, and to wait there would stop the queue for good.
  - A quit from outside always gets "later". Nobody works: Usta stores what is left (the usual 3 s) and says yes. Somebody works and the Dock asked: Usta says no and asks the question of ⌘Q, so nothing waits. Somebody works and the Mac wants to log out, restart or shut down (`why?` in the event): the Mac waits for the answer.
  - One term of 25 s holds for the question and for all that follows a yes: 3 s of it are kept for storing, 8 s when a scenario runs and its devices get their settings back. Nobody answers in time: the answer is no, the question goes and the agents go on. macOS should then say itself that Usta interrupted the logout. How long macOS waits is not documented where we looked: a developer measured about 30 s in 2008, from memory it was 45 s. 25 s stay under both.
  - For the Mac a Claude session at rest is not a reason to ask, its conversation is saved. One that waits for an answer is, and so is one whose agent left a command running (a build, a server): `TaskSession::commands_left_running`, counted when a command goes to the background, set right by the list in the main agent's `Stop`, zero again when Claude starts, resumes or leaves. ⌘Q names it apart: "One agent left a command running".
  - A question nobody called for in this window has the keyboard on Cancel: Enter meant for a message stops nobody. ⌘Q keeps it on the answer.
  - A minimised window is taken out of the Dock before the question (`deminiaturize:`, GPUI has no call for it). Not seen live.
- 2026-12-25. **Git is work for the end of the day** (`cockpit/at_work.rs`, `quit/half_done.rs`). A merge, a commit and a push count when the Mac wants to end Usta; staging, discarding and undoing take a moment and do not. ⌘Q does not ask: git goes on without Usta there, a logout ends git too. When nothing but git is at work, 3 s pass first without a word (a commit takes less than one), and the question goes by itself when git has ended, the Mac then goes on. A push has words of its own: it does not stay half done, it does not arrive.
- N-03 adds "Leave them working": `dialogs::decide` takes a second answer beside the first, `quit::may_go` is the only place that turns an answer into yes or no for macOS.
- A driven build can ask itself to quit: `USTA_DRIVER_QUITS="<ms>:<reason> <ms>:<reason>"` with `logo`, `rest`, `shut` or nothing after the colon. The event goes through the real AppKit. From another process macOS would ask the person for consent.

### A picture from the pasteboard

- 2026-12-25. **A picture from the pasteboard is read by a process beside Usta** (`ade-ui/src/carried/aside.rs`, `board.rs`; the door is `--read-pasteboard <name> <count> <folder>`). The app that copied a picture may hand it over only when asked, and reading waits for it: with one that hangs `dataForType:` came back after 60 s, on the main thread.
  - **Why a process and not a thread.** `NSPasteboard` is one object per name in a process and not safe off the main thread: six runs of six ended in a crash when a thread read while the main thread wrote. The older C interface survived the same runs, but its header says "Not thread safe", and a crash of Usta would end every agent.
  - **What the main thread still does:** it asks which kinds lie there and how often the pasteboard was written (thousandths of a second, also with an app that hangs). The reader gets the name and that count, and reads nothing when something else was copied since.
  - **Limits:** the reader says when it begins; from then on it has 2 s to get the picture and, once it has it, 10 s more to write it down. Up to 10 s are for its start, macOS starts programs slowly under load. The window waits for none of it. A reader nobody waits for any more ends by itself (`alarm`).
  - **The same picture is read once at a time:** a held ⌘V starts one reader, not one per repeat (`Shelf::is_reading`, by the name of the pasteboard and its count).
  - **The file** belongs to the person alone (600, its folder 700). It is written beside its place and moved there whole; a half goes with the reader.
  - **Privacy of the pasteboard** (macOS 15.4 and later): macOS may ask before a program reads the general pasteboard; a paste by hand is always allowed, a reader beside Usta probably does not count as one. When macOS has asked (`accessBehavior` is Ask or Deny), the reader waits 30 s for the person instead of 2. The first question of all comes only while it reads: after 2 s of silence the main thread looks at the state again (`Guard`), and when macOS has begun to ask, the rest of the 30 s is waited too. A refusal says "macOS didn't let Usta read it", "Allow it in System Settings". The reading stays beside Usta. Not seen live: it needs the general pasteboard of the person.

### A child that died before it ran

- 2026-12-25. **A child could die before it ran.** On macOS `fork` in a process with several threads kills the child when another thread wakes `libnotify` for the first time in that very moment ("os_once_t is corrupt", crashed on the child side of fork). Rust sees no error; the terminal hears of the end, but Usta called it "stopped by something". Seen in tests, never reported by a person. In a tiny program 563 of 1 000 children died so, and none when the library was awake before. `ready_to_fork` in `ade-core` wakes it; every start of a child that forks calls it.
- 2026-12-25. **Started once more, not twice.** A program that a signal ended before a word on the screen and before its first hook never ran: Usta starts it again by itself, and says "did not start" with the signal when that happens twice. Only within 2 s of its start: a command that worked in silence and was killed later was meant to stop. Whoever spoke or was heard is never started again, and a push never at all.

### Colours and words

- Every colour of a view is a role now. A look is one TOML file (`crates/ade-ui/src/look/ready/black.toml`), read once into `Look` and worn through one door, `look::wear`, which dresses GPUI Kit from the same roles (`look/kit.rs`). `cx.look()` costs what `cx.theme()` costs: one lookup of a global.
- Black is what it was: every field of the kit's theme and every former constant is compared with its value before (`look::tests::black_is_what_it_was`), and 88 pictures (20 scenes, Settings, the palette, New session, Changes, the gallery at three sizes) are compared with those of the build before by a program. The tolerance named beforehand: a channel may be 1 of 255 off, more than that in at most 0.01 % of the points. Between two runs of the same build only the scene `board` and one row of live bars in the gallery (at most 0.033 % of the points) tremble.
- `settings.json` knows `look`, `text_size`, `density` and `tongue`. An unknown value costs only itself. Nothing in Settings shows them yet. `Prefs` is no longer `Copy`: `prefs::read(cx)` lends it, `prefs::current(cx)` gives a copy.
- Every word a person reads comes from one catalogue, the crate `ade-words`: `words/<area>.toml` holds the languages side by side, `build.rs` turns each key into a Rust function. A missing key, a wrong parameter, a missing form of a number or a brace that does not match is a build error that names the file, the line and the key. No runtime dependency; a word without parameters is a `&'static str` and allocates nothing.
- English, Russian and Kazakh are known. Since 2026-12-26 Kazakh lies in files of its own, `words/kk/`, and every phrase has it. Two readers went through it and it is on since 0.7.0 (`KAZAKH_IS_READY`: Settings, the language of macOS, `Info.plist` and `kk.lproj` all follow it); the owner may still change twenty-five words. GPUI Kit has no Kazakh, so its own few words (the menu of a text field) stay English there.
- The language changes through one door, `tongue::speak`: the words, the kit's own words, the menu bar and the windows, without a restart. It is not offered to people yet (`tongue::IS_OFFERED`). To look at it, a build with the driver takes `USTA_TONGUE=ru`.
- Moved: Settings, the menu bar, the commands and the palette, the notes of a session, ages, durations, sizes, tokens, days and resets. What is not moved yet is listed in `words/not-words.txt`; the list can only become shorter (`outside::no_word_outside_the_catalogue`). A folder that is not in it takes its words from the catalogue from the first line, in every crate under `crates/`. A branch that was begun before the catalogue and brings a new file with words turns this test red after its merge: move the words, or name the place in the list while it is still old.

F-04 is closed: run 51710522808 of the check is green on GitHub's `macos-26`.

- 2026-12-25. **Memory that grew with the age of a session** (F-13). Four hours with 20 agents: 619 MB after the first hour, 790 MB after the fourth, 44 MB an hour and no end in sight. Three owners, found with `leaks --traceTree` and `malloc_history` on a run at 15 times the pace:
  - **The window held every event of every chat** (`CockpitState.timelines`). The limit counted rows, 1500 of them, and a row is up to 50 events, a block of a subagent up to 40 rows of its own. Twenty chats of four hours each stood at about 1250 rows and were never cut. A chat is now cut by what it holds: 3000 events for the one in front, 600 for the others (`cockpit/aside.rs`). A chat aside also lets go of the edits and checks from before the cut, up to 2200 with their diffs; opening it reads them again (`Store::what_came_before`). The number of changed files stays true meanwhile, also when they cannot be read. Without a history on the disk, while it cannot be written, or once it is damaged, nothing is cut below the old limit.
  - **What works or waits for you is never cut and is not counted**, so ten subagents at work do not push the chat out. The last request always stays. Between it and the end of the chat a part may be missing; the timeline remembers where its end begins (`Rows::begins`), and scrolling up reads what lies between.
  - **The bridge remembered every report of every subagent**, with its text, for as long as the session lived. It keeps the words of the last 64 reports; of the others it keeps the number, the time and the cost, so a cost that comes late still finds its report. It knows at most 320 subagents of a session; one that works is never forgotten.
  - **Terminals.** 10,000 lines of history for each agent, and `Row::grow` of alacritty doubles the room of every row when the width changes. The terminal behind a chat keeps 3000 lines. After a change of the width a thread of its own gives the spare room back, 256 rows at a time, once the width has stood still for 0.4 s (`ade-terminal/src/tidy.rs`). Doing it at once cost 2 to 40 ms for each step of a window being dragged.
- A test that counts what is held keeps `Weak` handles of the events it gave (`pages_aside`, `timeline_kept`), or counts blocks by their size in an allocator of its own (`ade-terminal/tests/all/weight.rs`). None of them measures time.
- 2026-12-25. **A check that resets the project made Usta wait until the limit** (`ade-git/src/quiet.rs`). Git tells its hooks what it is doing (`GIT_REFLOG_ACTION="merge …"`), so a `git reset` made by a check writes a line into the log of HEAD that reads like the merge itself: "merge refs/remotes/origin/main: updating HEAD". Usually Usta saw first that the files had been put back. On a loaded Mac she saw both at one look, took the merge for done and stopped looking; the check went on for ten minutes. Now a line counts as the arrival only when it leads to a commit that holds the merged work, and a line that leads nowhere counts as nothing. The commit is read from the line and not from the branch: git writes the line a moment before the branch moves. Found by the full check at a load of 300; `merge_tries::a_reset_made_by_the_check_itself_…` makes it certain.
- At the pace of 15 times: 818 MB before and 312 MB after at 6,200 turns of 20 agents, 348 MB at 14,453 turns, twelve hours of work. The run of four hours on the repaired build is under way, its number follows here.

Not seen by eyes yet: the quit from the real Dock, a logout and a minimised window (F-11), and `⌘V` with the general pasteboard of the person (F-15). Both are a few minutes of the owner's time.

### The answer that moves nothing (S-01, 2026-12-25)

- The jump was 70 pt for 7 frames: the foot of the chat grew by the row of Auto, Opus, High and the status line, and a list that follows its end went up with it. Now the list lets go of its end while a card folds (`session/settling.rs`) and takes it again after; the card gives back exactly what the foot took.
- A refused request of a helper stays an item of the main flow (`Timeline::place`), after a restart too; what Claude refused by itself goes to the steps of the helper as before.
- Whoever leaves the end of the feed says so in one place, `goes_elsewhere`; the scrollbar is noticed by the text that has moved.
- `still_text` looks at every drawn frame, also those between two settled ones: Allow, Always allow, Deny, a question, a plan, the main agent, two answers in a row, words that come with the answer, a reader further up, reduced motion, at three sizes.
- A card that left in one batch with a new row went away in one frame, without a word. It folds as well now.

## Also in 0.5.1, beyond Foundation (2026-12-25)

The owner's word on 2026-12-25: what is ready goes out as it lands, without waiting for its stage. So 0.5.1 also carries the first pieces of the next stages. The editor's files, the host and its wire are in the code and show nothing to people yet.

### A row, a command, a count

- `signal::line(session, around, now)` is the one source of a session's sign, words and steps for the sidebar, Home, the palette, the tooltip and VoiceOver: 30 states, a table test in both languages (`signal/line/tests.rs`, samples in `gallery/samples.rs`, drawn in `--gallery` under "States of a session"). `Around` is what the session itself does not know: awaited agents, the queue, a start, a question in the terminal, the names of the checks.
- No raw command, code or words of the model stand in a row. What the model said about its command (`activity_note`) and the first words of its last answer are in the tooltip.
- `GroupKey::Active` became `NeedsYou` and `Working`; a folded `active` of an older `layout.json` is read as `working`. The count "2 need you" and the group are the same list: a session cut off by the end of Usta stands in it for three days, not in Earlier.
- `cockpit/steady.rs` holds the order of the list while a hand is near, by two signs of their own: ⌘ as long as it is down (or until the window is left), the pointer for 5 s after its last move over the list. The order is let go when neither holds, 300 ms after the last one. What the person does to the list (pins, projects) is done at once. ⌘ is heard only when something in the window has the keyboard.
- A row claims only what Usta knows about this turn (`signal/turn.rs`, read once for each change of a timeline): "no files changed" when the turn edited nothing and either ran nothing or git is clean and has no new commits; "Finished" alone when that is not known.
- `SessionTask::is_current`: a new prompt leaves the plan of the last one behind, a step that is touched again brings it back, a deleted step is dropped. `TaskSession::steps_now()` is what a row counts; kept in the JSON of the tasks, no migration.
- `sidebar/room.rs` lets a line travel (`Travel`, `Stay::Moves`), `sidebar/moves.rs` draws it and the plate of the open session.
- `names.rs`: short names by meaning, `reaches` measures a text.
- What a command will do is read by one function, `ade_core::wish`: 67 kinds of commands with their words in the catalogue, a weight (usual, noticeable, cannot be undone) and the consequences. The table and its 105 cases are a test (`wishes::every_command_of_the_table_is_told_in_both_languages`), so are the 109 commands of the review (`doubts.tsv`). **In doubt it is "a command"**: `$( )`, heredocs, `sh -c`, `xargs`, `find -exec`, a changed `PATH`, invisible characters, and a known program with arguments that are not understood: a variable, an option that runs another program (`--exec`, `--script-shell`, `--upload-pack`), a config from elsewhere, a path outside the project, a write into `.git` or `.claude`. A step in doubt keeps only what is noticeable or cannot be undone, beside "and run other commands".
- A path is read from where the agent stands: `wish::Place { folder, at }`, the folder of the project and the `cwd` of the hook. A script that was downloaded a step before is "a script from the internet".
- `Fact::Runs(Wish)` is what a command does now, `Fact::Wants(Wish)` what is asked. No raw command and no words of the model stand in `activity` and `attention` any more; what the model wrote about its command is `TaskSession::activity_note`, for a tooltip. `Asked::wish` carries the same wish to the card.
- `session.doing()` gives the fact with `since`. The engine itself turns a step that is over for 2 s into `Thinking` (`Live::thinks_again`), so a window has nothing to time and no extra event is sent between two quick steps. When a short step beside a long one is over, or a request was allowed, the step that still runs is told again. A step that was refused is over. `session.silent_for(now)` is some after 3 minutes without a word while nothing runs.
- `rested_at` is set by the engine and by the window when a session stops working, `seen_at` only by the window (`session.is_seen()`, kept like a name through `Store::keep_marks`), `has_news()` compares them. Schema 12.
- `Toil::Checks` for tests and code checks, `Toil::Waits` also while the agent waits for a subagent in the foreground.
- `Picture::each_agent_once()` is the one way to count: the helpers, and one row for an agent that was launched under one key and heard under another. `at_work()`, the headline, the chat and the list of sessions stand on it. The chat takes its rows from the picture, so a nameless helper that was not placed has no row there, as in the panel. Once its launch is back, `Picture` remembers both keys as one (`also_heard_as`) and the steps stand in the row of the launch.
- `team_view::count` compares the tab, the headline and the chat at every step of the scene `team`, with three helpers of one kind, with two parties and when Claude itself asks.
- The words of the team, of the crew in the chat, of the roles and of the status line are in the catalogue (`team.toml`, `crew.toml`, `roles.toml`, `status.toml`), in English and Russian. Roles have Russian names ("Сборщик 2"), so a sentence never inflects them: "Claude ждёт: Сборщик 2 и Тестер".
- `Told::SubagentsWorking` says "3 agents at work", the old sentence is still recalled. `Told::SavedAgain` is a fact beside `PartNotSaved`.

### The palette, New session, ending a session

- The palette orders its rows itself (`command_palette/rank.rs`); the kit's own filter is off, because it keeps the order of the list. A row has names (its label and, in another language, the English one) and words that only belong to it.
- `shortcuts/step.rs` holds the steps of the open session. `possible` decides which are offered and is asked again before one runs. When `Next::of` of Changes is there, `possible` should ask it.
- The words of `sidebar/`, `session_menu/` and `command_palette/` come from the catalogue.
- Gone: the field in the sidebar, the action `SearchSessions`, the query of `sidebar_groups`.
- The task of a new session waits in its queue from the start (`Cockpit::say_first`) and goes when Claude Code is ready, after its own first questions. In a new worktree it travels with `SlotStart::task`.
- With "Run the setup first" the task has its own reason to wait, `Wait::Setup`, until the Setup tab ends (`cockpit/slots/setting_up.rs`). A setup that failed is told once and the task goes.
- What was written in the form is wiped only when it went with a session that began: not with Codex or a shell, not when the worktree could not be made, not when the project left meanwhile. While a worktree is prepared the form cannot be changed, and it looks for the fault at the project it was started for.
- `TaskSession::waits_with(task)` names a session by its task and sets `titled_by_its_task`, so `nothing_was_said` still knows that nothing was said. The mark is not stored: after a restart it is found again from the queue (`cockpit/first_tasks.rs`), whichever comes back first.
- The words of `new_session/` come from the catalogue.
- `session_menu::what_stays` asks `Cockpit::returns`: Codex, a shell and a session nobody spoke to cannot be resumed, and the question says so.

### Facts instead of sentences

- What the engine says is a fact now (`ade_core::Fact`), kept beside the English sentence it was written as. The sentences are the keys of `crates/ade-words/words/facts.toml`; the generator makes of them the enum `ade_words::Told`, its words in every language, and the way back from an English sentence of an older Usta (`Told::recalled`, `Told::exactly`). Schema 11: `trace_events.fact`, `sessions.activity_fact`, `sessions.attention_fact`. The columns with the English text are written as before, so an older record, the search and the note for the agent read what they always read.
- Nothing is decided by a sentence any more: what the eagle shows (`TaskSession::toil`), whether a subagent left without a report, whether a session stands at its trouble, how many subagents are waited for, what a request wishes. `facts::no_sentence_decides` reads the sources and keeps it so. Two places left read words that are not ours: how Claude Code's own notice says that a subagent failed (`timeline::subagent::failed_by_its_report`), and what the eagle shows while the line of work is in the agent's own words, such as the description of a command (`Toil::of`). An older record without a fact is read the same way.
- `Toil` knows two more states, `Checks` (the project's checks run) and `Waits` (for subagents). The eagle thinks in both, as before, until they get a figure of their own.
- To change an English sentence in `facts.toml`, put the old one in `was = ["…"]` of its key and add the new one to `words/facts-written.txt`: stores of people hold the old one. `facts::a_sentence_that_was_written_is_not_changed_in_silence` asks for it.
- To say something as the engine: `session.does(Told::Reading { file })`, `session.asks_for(..)`, `TraceEvent::new(.., Told::Interrupted)`. To show it: `session.activity_said()`, `attention_said()`, `event.said()`. The fields `activity`, `attention` and `summary` are the English text and are not for the screen.

### The device board

- 2026-12-25. **The last screen of a lane is its own.** The board took the newest picture of the phone when the window heard that the lane was over. By then the phone could be with the next lane: in the test 1.26 s later. The runner now lets a `Curtain` fall in the moment before it puts the settings back, and the painter hands that lane no picture taken after it. If the painter was late as well, the picture is a little older, but never somebody else's. Its test failed now and then: on a quick machine the second lane reached the end of the scenario before the window looked, the run was over and the board had put its pictures away, as it should. The test moves the clock of the phones itself now, so the second lane stands still while the window looks.
- 2026-12-25. `board_start::a_lane_is_taken_over_and_given_back` clicked on a lane that could be over already: the demo phone needs a second or two for all its steps, a busy Mac longer for one frame. A click after the end gives the same failure. The phone keeps time by hand there now and stands still while the test holds it.
- 2026-12-25. `glass::tests::the_newest_of_many_pictures…` wanted the newest picture within a second and got it later on a busy Mac. That no picture waits in a line is counted now: after the last one the painter shows at most what it had begun and the newest.
- 2026-12-25. **A scene is ready when the window shows it.** `board_scenes::the_report_of_the_scene…` fell once at load 150: "Earlier runs" was missing. The scene asked the runner whether the run was over, and the runner knew it a moment before the board had drawn it. In that moment the headline is right already and the page still belongs to a run that goes on. `is_ready` and `is_settled` wait until the desk of the window says the same as the runner. Only tests, pictures and films of scenes ask this, no person sees it.

### Behind closed doors: files of the editor

- 2026-12-25. **The door asks everybody.** Every command of the palette names its part itself (`FOR_EVERYBODY` or `Some(Part::Code)`), it does not compile without an answer. An action behind a shut door is gone from the palette, the menu bar with its submenus and every table of keys, the terminal's and the live screen's too, and its handler does nothing if it comes all the same (`shortcuts::anywhere`): a forgotten button opens nothing. Samples of `--gallery` and scenes of `--scene` can be behind it as well.
- `closed.rs` holds that every name behind a door is the name of an action, a sample or a scene that exists, and that a command and its action stand behind the same door. `as_in_a_release_without` shuts any action for a test.
- `as_in_a_release` is true for one thread: work in the background of a test sees the doors open. Ids that a part draws (`marks`) cannot be checked for spelling, only for absence.
- 2026-12-25. **`ade-files`: a file is saved without being spoiled (C-04, first part; nothing on the screen yet).** The new text is made ready in Usta's data folder, dressed like the old file and exchanged with it in one call (`renamex_np`, `RENAME_SWAP`); what came out is read and compared, so a text somebody wrote in between goes back and the save is refused instead of winning. Beside the file nothing is ever seen: a temporary file there could be committed by an agent with `git add -A`, and `.gitignore` would not know it. Only on another disk it lies beside.
- Written in place, with a copy that is offered after a crash: more than one hard link, a rule that forbids deleting, a folder that may not be written, a disk that cannot exchange, a project that asks for it.
- **Facts of macOS, seen by tests.** `fcopyfile` changes the quarantine note while it copies it, so every note is compared and written again byte by byte. FAT32 takes `RENAME_SWAP` and `RENAME_EXCL` without an error and does a plain rename that destroys the target: the disk is asked for its abilities first (`ATTR_VOL_CAPABILITIES`). `access` with the bit `_DELETE_OK` tells whether a file may leave its folder.
- One save takes 5.5 ms at 5 KB, 6.6 ms at 0.5 MB, 17 ms at 5 MB (median of 40, debug build, M4 Pro, load 12 to 22), most of it the full flush of the new text; the folder and the earlier version get a plain `fsync`. Never on the main thread. (With the new text kept as well: 0 to 2 ms more for a usual file, 10 to 25 ms more at 5 MB, measured in turns at a load of 50 to 90.)
- Earlier versions: `kept/` in the data folder, one a minute for a file, 7 days or 200 MB, not in Time Machine. The exchanged file itself is moved there, so what a late writer still adds is in it; the versions of the last ten seconds are never thinned out, and one that was changed after it was taken is not thinned out at all.
- Nothing is kept of a private file. A link is judged by both names: `.env` that leads to `shared.dev` is private.
- A private file (`.env` and its like) is never made ready beside itself, not even on another disk: a name like `.env.usta-1a2b` is one that `.gitignore` may not know. There it is written in place, and for those milliseconds its old text lies in the data folder with rights 600; it is erased when the write is over, offered and then erased after a crash, and a copy without its entry is erased at the next start.
- macOS lists the second fork of a file (`..namedfork/rsrc`) up to 20 ms late when the program that wrote it has just started, 42 times in 9 600; the length of the fork is compared before the exchange, and when it differs the file is written in place.
- Known: a program that opened the old file before the exchange and writes into it afterwards writes into the kept version, not into the file. In place there is no such exchange, so a write in the last microseconds before ours is lost.
- 2026-12-25. **`ade-files`: the person and the agent in one file (C-05, C-04, without a screen).** `Basis` is the text that was last the same here and on the disk; `meet` joins the person's text and the agent's over it. What does not touch is joined, what does is a `Clash` with both texts, settled place by place or at once; above 2 MB nothing is joined and both are shown whole. A merge of 2 MB takes 12 ms, 254 ms in the worst case tried (lines that repeat).
- **A hole in the plan, closed.** An agent that read the file before the person saved and wrote it afterwards took the saved lines away: the text on the disk was newer, the editor had nothing unsaved, so theirs came in and ours was only in the undo stack. The race lost such a line within 40 rounds. Now every save puts its own new text into the earlier versions too, so it is there also when the tab is closed or Usta has ended. The one of the last save stands for the file itself and is not listed while the file says the same; when somebody wrote over it, it stays its seven days like everything that was put aside, and neither counts in the 200 MB. `Basis::meets` names the saved places that are what they were before the save (`Overwritten`), with the text to put back; an agent who only went on from our text, or rewrote our lines his own way, is no such case. A line counts only when the whole file has fewer of it than what we saved, spaces aside, so a formatter and one brace among many are not told. `is_kept` is false for a private file, of which nothing is kept: there every saved line that is gone is told, also when it was only rewritten. The file goes before the copy of it: when the disk has room for one, the copy gives way.
- **What a late writer adds.** A program that opened the file before the exchange writes into the old one. `Saved::taken` holds that file open, also when it has no name any more; `Taken::late` tells after a second (`LOOK_AGAIN_AFTER`) whether somebody wrote into it, and `Basis::meets_late` lets it meet the text like any other edit.
- **The path of a file is asked from its folder, never from the file.** `realpath` looks the name up from the file itself: while a program renames it into a backup and writes a new one, 1 answer in 1 000 was the name of the backup, and the save would have gone there.
- **The start puts leftovers in order** (`at_start`, off the main thread, before the first frame): files written by half are offered, a secret text is erased, a leftover without its entry is found again by its own name, old versions and drafts go, drafts come back. A draft whose text before is lost is offered against an empty one. It belongs behind `usta.lock`; all the same the drafts have a lock between processes of their own (`drafts/lock`), and what cannot be locked within two seconds is not cleared.
- **For whoever calls `save`:** a text that comes from outside (a paste, a language server, a formatter) goes through `plain`. A `\r\n` that slipped through does not spoil the file any more, but the text on the screen and on the disk would differ until the next reading.
- The race: 8 files, 250 rounds each, in half of them the tab is closed after every save, the agent writes in place, in place with a pause between emptying and writing, by a rename or at the end; after every round each line either side ever wrote is on the disk, in the editor, in the earlier versions or in the refusal. The seed is printed, `USTA_TEST_SEED` repeats it. Broken on purpose (what came out of the exchange is not compared, or goes back without a look) the test fails.
- Unsaved text: `drafts/` in the data folder, one file for a document that is replaced whole, the text before it once beside it. Every write takes a turn, so a late one never brings a draft back that was saved or thrown away. After 30 days or above 200 MB it goes to the bin under the name of its file.
- The watcher of the open files uses the events of macOS only to wake up and then asks each file itself, 40 ms after the last event and at the latest after 250 ms: 200 writes in a row are told in 5 words.
- **Facts of macOS, seen by tests.** An exchange is told to other programs like a new file at the same path, from another folder too, so a dev server sees a save. A program that keeps the file open while it writes is told only when it closes it. `similar` takes a lone carriage return for the end of a line, the editor does not.

### Behind closed doors: the host

- 2026-12-25. **A terminal as one string (host, step 3 of N-01).** `Emulator::replay()` writes down everything a terminal shows and knows: history, screen, the primary screen under the alternate one, colours, links, wrapped lines, modes, scroll region, tab stops, charsets, both cursors. Fed to a new `Emulator` of the same size it brings back the same terminal, and it goes on the same way. It is plain ANSI, so an older or newer window can read it.
- What the library does not tell (`replay/probes.rs`: the scroll region, the tab stops, the active charset) is found by moving a cursor over a blank page and putting the real page back.
- A replay may be taken in the middle of a sequence or of a letter: `boundary.rs` keeps the bytes that have begun, they stand at the end of the string. A synchronized frame that has begun is shown as far as it came.
- Held by a test that writes 400 random programs into a terminal, compares it with its replay, lets both go on and compares again. What it does not carry over: the cursor saved in the alternate screen during an earlier visit, the stack of titles, a cursor saved apart when the real one stands outside its region in origin mode, and a wrap mark on a line whose last cell the cursor is waiting at.
- An unfinished string longer than 1 MiB is not kept, only that one has begun. Left out by name, held by a test over every mode: the vi mode and the keyboard of kitty, which is off in Usta.
- The size must be the same. The title is not in the string, the host sends it beside it.
- 2026-12-25. **Events on a wire (host, step 4 of N-01).** `wire::write` and `wire::read` turn a `BusEvent` into one line of JSON and back. A field nobody knows is passed over. An event of a kind nobody knows, or with a word nobody knows inside (a new status, a new sort of row), is `Unread::Unknown`: the reader passes it over and counts it. Anything else is `Broken`. `serde` has the feature `rc` for the `Arc` inside the events.
- `crates/ade-core/tests/fixtures/wire/1.jsonl` holds one event of every kind as the first host says it. It is never rewritten: a window must read what an older host says. A field added to an event later needs `#[serde(default)]`, or this test turns red. A new kind of event turns `every_event_comes_through_the_wire_whole` red until it is listed.
- The command of a card on a private tool is never stored, but whoever answers has to see it. The line on the wire has a field of its own for it (`unsaved`), beside the event. So a frame is never written into the journal.
- `EventBus::crossing(Way)` is one end of a bridge between two buses. What `arrives()` publishes never leaves by the same crossing, so nothing comes back as an echo, and a second window still hears it. One bridge for one window: two between the same buses would hand an event round for ever.
- On its way to a window: with 8,192 events waiting, the rows, sessions, handoffs and activities that follow are left out until the window has read everything older, then `Lagged` says once how many. Whoever reads the store then reads the newest. Replies, projects, deletions, proofs are never left out. On its way to the host nothing is: what a window says is in no store yet.
- A crossing holds the bus weakly: it is `Closed` once the bus is gone, and the recorder can finish.
- 2026-12-25. **The host as a program of its own (step 5 of N-01).** `crates/ade-host` builds `usta-host`: it holds terminals, a window connects to it, looks, types and goes away, the programs go on. Nothing in Usta starts it yet; what is seen of it later is behind `closed::Part::Host`.
- `usta-host run --data <folder>` takes `host/host.lock`, listens at `host/host.sock` (folder 0700, socket 0600, the user on the other side must be the same) and says `+` on its output once it is ready. A second one waits until the first answers, says `+` as well and leaves, so whoever starts it connects to the one that is there; if the first was just ending, the second takes its place. It leaves by itself after 60 s without a window and once nobody is left in the sessions of its terminals: a server left in the background keeps it. A path too long for a socket gets one in the temporary folder.
- `usta-host stop --data <folder>` ends every group of processes (SIGHUP, after 3 s SIGKILL), prints how many there were and returns 0. A host that does not answer is ended by its number from the lock, after a look that it is `usta-host`.
- **Frames** (`frame.rs`, `wire.rs`): length, kind, body; words in JSON, output of a terminal in raw bytes with its place in the stream. A kind nobody knows is passed over, a field nobody knows as well. Up to 64 MiB to a window, 8 MiB from it, 64 KiB for `Hello`. `tests/all/frames.rs` holds the numbers and the shape of the first frames, they never change.
- **A window that looks** gets one `Snapshot` (step 3) and from then on every byte. More than 1 MiB waiting for one terminal is thrown away, and once the rest is out a fresh snapshot follows. The terminal itself never waits for a window. When one window changes the size, the others are shown the terminal anew.
- The host answers the questions of programs (where is the cursor, what colour), a window must not answer them a second time: its emulator puts them into `Emulator::asks()` and forgets them with the next bytes.
- **Events.** The host has a bus, every window a crossing over it. A window says who it is (`Hello.window`, the same for its whole life); when it comes again, its old bridge goes before the new one stands, two would hand an event round for ever. After `Welcome` it reads the store and hears everything that follows.
- What a window says has a number. The host answers `Heard {number}` and tells in `Welcome.heard` how far it got, so after a break the window says the rest again (`Letters`), and what came twice counts once. The host remembers 64 windows.
- One event is 4 MiB at most (`LONGEST_EVENT`). A longer one, such as the call that writes a large file, is not sent to a window: it is told as `Lagged(1)` and read from the store. A card is an exception, it always arrives and is never skipped: the store does not keep the command of a private tool. A word the host cannot read comes back as `Refused` with its number, so the window can say which answer did not arrive; if the connection broke before that, `Welcome.refused` says it.
- **For step 7.** Events that cross at the same moment arrive in another order on each side. A window must not send its copy of a session: it asks for a change (rename, settle, archive) and the host, the only one who writes, publishes the session. Otherwise the two sides differ until the next event of that session.
- **Who may speak (decisions 19 and 20).** The host looks at who knocks, sends a random number (frame 64) and does nothing before a `Hello` that carries it, within 5 s; what came before the number is dropped, and after `Hello` it has to be the same program as before (the audit token changes with `exec`). A caller must be the same user; neither it nor any of its ancestors may be the host or live in the session of one of its terminals, also of a terminal that ended while something is left of it. So a program that an agent runs cannot answer for the person. In a build signed with a team the caller must carry the same team and be `dev.usta.app` or `usta-host`; such a build has to be signed with `--options runtime`, which comes with R-01.
- **What stays open in a build that nobody signed, as today's:** a program of the same user that left both the session and the family of its agent is let in. Seen to work: `setsid` with a double fork, `osascript` started from there, `launchctl submit`. The mark of the responsible process would close all but the last one, it is a private API of Apple and is not used.
- **Who answers for the host.** A window and `usta-host stop` look at the program behind the socket before they say a word, and once more after `Welcome`: it has to be the `usta-host` beside this Usta, or one that began before that file was put there (an update). A stranger's socket is not spoken to, the living host puts its own back within 2 s, and a new host does not wait for a stranger.
- A window may say only what a window says (new sessions, projects, deletions, answers, going back); an answer is taken only for a card this window was shown. A window of another major protocol may look, type, resize and stop, nothing else.
- **What it may weigh.** 1 MiB of typing or answers that a program does not read, then they are dropped and the window is told (`NotTyped`); one paste of up to 8 MiB passes whole when nothing waits; one picture per terminal waiting for a window, 32 MiB at most with the newest lines; a window that leaves 4,096 words unread is let go. A string (title, clipboard) is passed on only once it ends, and one longer than 1 MiB is dropped.
- **What it stands on.** The lock is on the folder `host` and on `host.lock`. Every 2 s the host looks whether its lock and its socket are still there and puts them back; whoever starts meanwhile finds the living host. Links are not followed, the folder has to belong to the user.
- `stop` ends whole sessions, with jobs of their own group that do not hear a hang-up, also behind a frozen host. TERM, INT and HUP to the host do the same. A frozen host cannot say what its closed terminals left in the background, that stays. After `kill -9` of the host a program that ignores a hang-up lives on, nobody is left to end it.
- An ended program is kept for the next window with its last 256 KiB and no open file, the last 32 of them.
- The host gets a short environment (`HOME`, `PATH`, `SHELL`, `TMPDIR`, the user, the language); everything else comes with each program from the window that starts it. It writes into the journal of F-09 (`--journal`); `host.log` has only what the system prints.
- `ade-terminal`: `hold()` runs a program in a terminal and gives its bytes to whoever `Hears`; `Terminal` for the window stays as it was. `polling` was in the tree through `alacritty_terminal` and is named now.
- 2026-12-25. **Hooks can reach the bridge through a Unix socket (decision 16).** `Bridge::start_at_a_socket` stands at a socket file (0600, in a folder 0700) instead of a port, for the host. The first line of `bridge/endpoint` is then the path of the socket, the hook script calls `curl --unix-socket`, and so does the tool proxy. The window's own bridge stays at its port. Another user of the Mac cannot stand in that folder. A program of the same user can: every 2 s the bridge looks whether the socket is its own (device and inode); a missing or foreign one is replaced, the key changes with it, and `Falls::is_misled` tells the person. Up to 2 s of that stay open.
- Retries, the number of a question, the silence that is counted and the frozen host work the same behind both; `sockets.rs` checks each through the real script. A bridge that leaves removes `endpoint` only if the key beside it is its own, since the next host stands at the same path.
- A bridge that leaves removes the socket only if it is still its own. A folder that is a link is not stood in.
- At a socket a hook that finds nobody (a full queue of connections) knocks up to eight more times within a second, with the whole call.
- **A host that is gone lets no call of its own agent pass.** Agents of a host work without a window, so nobody would see that what Usta forbids is not checked. `hold` puts `USTA_HELD_BY` (the process id of the host) into everything it runs. `guard PreToolUse` refuses by itself only if all of this is so: `USTA_SESSION` is set, the first line of `endpoint` is a socket, its owner is dead and is the one in `USTA_HELD_BY`. Everybody else passes: a `claude` the person started in a terminal has no `USTA_SESSION` and leaves the script at its first line, without looking for Usta. A host that leaves in order removes `endpoint`, and a window at a port behaves as before.
- The mark that a host is frozen (`endpoint.stalled`) counts only while its owner lives, and at a socket "nobody listens" after all tries is a refusal, not a silence: only the silence of a living host lets calls pass for a while. A hook does not go through a folder that became a link.
- What stays open: if `endpoint` is deleted while the host is dead, its agent passes, because that looks like a host that left in order; and an agent that outlived two hosts passes, because the second one did not hold it.
- 2026-12-25. **A shell of the window at the host (step 6 of N-01).** With `USTA_HOST=1` a session of the kind Shell and every extra terminal open at `usta-host`, which has to lie beside the program of Usta; agents still open in the window. Without it nothing changes.
- `Terminal` has a second way: `Terminal::far` draws and scrolls like an own one, what is typed goes out as `FarOrder`, and `FarEnd` takes in the snapshot and the bytes. It answers no question of the program, the host does.
- `ade_host::Link` is the window's side: one connection for all terminals. It starts the host if there is none, attaches again after a break and is shown everything anew, and says of a terminal whose host died that it ended. A host that cannot start is tried again after 0.1 to 5 s, the reason is in `Link::trouble()`; the window does not show it yet.
- Closing a tab or ending a session ends the program (`End`, SIGHUP, after 3 s SIGKILL). Quitting Usta leaves it running, and until step 8 no window finds it again: another reason why the door stays shut.
- What a program does not take (more than 1 MiB is waiting, or one paste is over 8 MiB) is not lost in silence: the window says "The program did not take what you typed".
- A tab that is closed ends its program also when the terminal was not open yet, and a tab that starts anew (Setup, Push) ends the one before. The host ends only a program it still remembers: the number of one that is long gone may belong to somebody else.
- If the connection breaks, what could not be sent is told back ("The program did not take what you typed"), a terminal that was asked for and an end that was asked for are said again to the next host. What was sent and not read by the host is lost in silence; on a socket of the same Mac this happens only when the host dies, and its programs with it.
- A new theme reaches the host (`FarOrder::Palette`), so a program that asks for the colours is told those of today.
- 2026-12-25. **A test of the host left it stopped.** `who_becomes_another_program_while_the_host_reads_is_not_let_in` stops the host, writes a hello and a terminal to it, and lets it go on. A socket of macOS holds 8192 bytes. The terminal carried the whole environment of the machine, so where that is larger the write to a stopped host never ended and nobody let it go on. The terminal has no environment now, a write that does not fit fails with its size, and every step waits for what happened: the host is stopped, the program became another, the host noted down the refusal. The host goes on after the test in every case.

### Files a new worktree needs

- 2026-12-25. **`.worktreeinclude`** (`ade-git/src/include.rs`, `include/{arrive,print}.rs`). The list has the syntax of `.gitignore` and stands in the root of the project. A file comes when it matches the list, git ignores it and nobody tracks it, in the project and on the branch of the worktree: a file the branch does not ignore would show up as a new one.
  - **Into a folder git ignores only by its name.** `.env` finds `node_modules/pkg/.env` too, and that is not what was meant. Such a file comes only when a pattern names the folder (`node_modules/`, `node_modules/pkg/.env`). Whether the folder itself is ignored says `git check-ignore` about each folder above the file. `git ls-files --directory` cannot be asked: it also names an ordinary folder whose files are all ignored.
  - **How it is written:** a clone on APFS, otherwise up to 200 MB for a worktree; beside its place first, then put there in one step that never replaces a file of somebody else. Rights are those of the project, also when they are closed later; the lock of the Finder does not come along. A link stays a link when it leads inside the project by a relative path; an absolute one would let an agent change the file of the project through it, so it stays behind and is named.
  - **What Usta brought is known by its SHA-256** in `slot-N.brought.json` (600, no contents). An untouched file is renewed when the worktree is given out again, goes when the project or the list has it no more, and does not hold the worktree from being removed. A changed one stays and holds it. A file that is already the same as in the project becomes ours, so an old key never stays behind.
  - **A secret never reaches the git of the project.** On an older commit, or a branch whose `.gitignore` does not know it, git sees a `.env` Usta brought as a new file, and what was left in a worktree used to go into a patch (`recycle.rs`, `git add -A`). Usta now takes its own untouched files away before it judges, releases or gives out a worktree. One an agent changed is private work: the worktree is not given out again. The patches themselves are closed (600).
  - **Nothing here refuses a worktree.** What did not come is in `Slot::left_out` with a reason (`LeadsOut`, `TooBig`, `Changed`, `Stands`, `Shown`, `Refused`); a list nobody can read is named too and takes nothing away. The window shows it in the piece about ports.
  - `ade_git::stays_in_the_project` names the private files that stay behind when there is no list yet.
- Build folders (`node_modules`, `target`) are cloned again into a worktree that is used again when they are gone there. Before, only a new worktree got them.
- The pool holds up to 16 worktrees of a project; a person's own setting still ends at 4 (`MOST_FOR_A_PERSON`), the rest is for the queue of the night.

## Seen at a glance (2026-12-25)

Stage 2 of the new plan, version 0.6.0 (criteria L, S and U): what happens is seen in one look, and the window comes alive. Released piece by piece, as the owner asked; the update inside Usta, the proof after a turn, the search in all talks and the languages follow.

### Home (S-03)

- `home/stand.rs`: the one sentence of Home, counted from the same rows that stand below it. `home/sections.rs`: which rows and headings stand, `home/row.rs`: a row, `home/flow.rs`: their motion.
- A section of Home follows the sign of the row (`HomeKey::told_by`), not the size of what is not committed: `Ready` is "Ready", `Answered`, `Stopped`, `NotStarted` and `Paused` are "At rest". Work that Claude committed itself is ready too; of three talks in one folder only the one that edited is.
- "Review" and the size of a change stand only where there are files to look at and the change is the session's own: it has a worktree, or it has edited a file, or nobody else works in the folder. The size is still that of the folder.
- A session that waits for the limit to reset does not work: "Waiting for the limit, until 14:00", at rest on Home and under its project in the sidebar.
- Who works without a plan is told by the last request (`Turns::last_request`), never by the first one; when it repeats the name, the row says what is being done.
- `Line::proof` is what Home says of a finished session ("Tests passed", "Not checked", "2 steps left"); the proof of S-08 takes its place when it reaches the window. `Line::shorter` is said when a line does not fit: "2 agents at work" instead of two names.
- A new prompt drops the finished steps of the last plan (`leave_the_plan_behind`), so the count begins anew.
- `names::Script` measures a text in a size and a weight; `plural::spelled` speaks of tasks in Russian: одна, две, три.
- The folder `home/` is struck from `not-words.txt`.
- `signal/line.rs`: a turn that edited files is `Ready` even when steps are left ("2 steps left"); a turn that changed nothing stays `Answered` ("Answered, 1 step left").
- `Cockpit::has_edited` answers `None` until the talk of a session is read. The size of a change of a folder that several sessions share stands only beside who is known to have made it, so after a restart it is not shown until the talk is read.

### What a request says (S-06)

- `Wish::asked(tool, detail, asked)` is the one way from a request to its words; the four places that had their own are gone.
- `TracePayload::Question` carries `about`, the explanations of the options; an old row without them reads as before.
- The words of the cards are in the catalogue (`cards.toml`). What the bridge wrote in English (notes, lasting rules) is recalled by the English template and said in the tongue of the window (`cards/worded.rs`); a sentence it does not know stays as it is.
- `Wish` keeps the count of each act (`Count::{Unsaid, Many, Known}`), different names in one command are counted once; an old row without counts reads as before. `Act::FINAL` is the list of what cannot be undone.
- Without a wish from the bridge a card reads the text it shows (`asked.text`), not the short line.
- The demo has the scene `permission-delete`.

### Looks (L-02, L-03)

- Six looks: Black (as before), Graphite, High contrast, Light, Kiiz, Dala. Each is one file in `crates/ade-ui/src/look/ready/`; `look::ready()` gives them, `look::follow(&prefs.look, cx)` puts on the one that is chosen. Settings, Look: Theme, or As in macOS with By day and By night.
- A look reaches what is open: `Look` is a global, lists forget their heights, terminals take the new palette (`Terminal::set_palette`).
- A terminal of a light look has a least contrast (`[terminal] least_contrast`): a colour that a program chose for a black ground is moved towards black until it reads. Black has none, so nothing is moved there. Lines and blocks that fill their cell keep their colour.
- Contrast is held for every ready look by the tests in `contrast.rs`: words, code on the page and on both bands of a diff, the signs of a diff, the terminal, words on an unlit phone. Amber is 3:1 on light grounds and 4.5:1 on dark ones: on light it is a dot and a line; a word in amber is `fill::waiting_word`.
- A word that a program puts on a filled row of the terminal, where it would be lost, is brought to 7:1.
- `USTA_LOOK=light` puts a look on in a driven debug build. `USTA_MEASURED_LOOK=light` does the same for the windows of the tests, for frame times: `USTA_MEASURED_LOOK=light cargo test -p ade-ui --release --test perf -- --ignored`.
- Dim text of a terminal steps back towards a light ground; on a dark one it is two thirds, as before.
- A picture that an agent drew wears the look: greys follow the ladder of its roles, turquoise, amber, red, green and the colours of charts become its own (`look/picture.rs`, `Picture::tinted`). A picture with any other colour stays as it was drawn, in a light look on a black plate. The same holds for the large view and for the saved file. Black repaints nothing.
- `[drawn] note` is the ink of words in such a picture; High contrast has white there. `[ink] at_rest` can be set by hand, the light looks do.
- Words on an unlit phone are light in every look (`fill::on_bezel`). Logos are repainted for light grounds in `look/logo.rs`.
- What gives way in a narrow panel: the folder of a file goes, the branch and the buttons under a phone take a second row.
- An unknown field inside `look` in settings.json is written back.

### Russian, the update, search, proof (0.6.1)

**look-russian**

- `tongue::Spoken` is the global that tells a change of tongue. A field that is born with a hint is made by `tongue::field`, it follows by itself. The cockpit tells Team anew from the chat (`Teams::says_it_anew`), closes git notes that only tell and says the faults again.
- A step of a team that the chat has already let go keeps the tongue it was told in until the next start.
- The privacy questions of macOS come from `assets/tongues/<code>.lproj/InfoPlist.strings`, a test holds them equal to the keys of `info-plist.sh`.

**feather-path**

- The new crate `ade-release` holds the whole path without GPUI: the offer in the answer of GitHub, the download, the proofs, the copy beside the app, the exchange and the way back. `ade-ui/src/release/` shows it and asks.
- Only the tag, the size and the hash are taken from the answer. The address of the image is made by Usta, the redirects may only be https. An older or the same version is refused before the download, and once more by the `Info.plist` inside.
- The order: `curl` into a folder of Usta, SHA-256 against `assets[].digest`, the image read-only and not browsable, `ditto` into `.Usta.app.update` beside the app, then the proof of the COPY: `codesign --verify --strict --deep` with the requirement of team `PLMP6KGXR8` and `dev.usta.app`, and `=notarized`. Nothing out of the image runs before that. Right before the exchange the copy is proven again, with the code hash it had the first time, so a copy that was changed in between is not put in place.
- The old Usta starts itself once more with `--finish-update`, which waits for the old process to end, exchanges both folders in one step (`renamex_np`, `RENAME_SWAP`) and opens the new one. The old one is kept until the new one has opened its store. When she does not come, the folders are exchanged back and the old one says Did not start.
- A broken download goes on where it was.
- `release_opened` in the layout file became `release_later`: a click no longer hides a version nobody has installed.
- `scripts/update-trial.py` walks the real path with a real window (the driver, no picture on the screen): two builds of one program, an own web server, an own folder. It checks the download with its cancel, a damaged file, a broken connection, a folder without rights, a wrong signature, a new version that does not start, and the good one, and takes a picture of each state at three sizes. The workflow `update` runs it on GitHub when the path changes, signed by a certificate made for the run (`scripts/trial-certificate.sh`), in English and in Russian.
- Only a build with the driver can be told another web server or another signer (`USTA_DRIVER_UPDATES`, `USTA_DRIVER_TEAM`). A release build knows GitHub and the team of Usta, nothing else.
- What only a real install shows: the proof of Apple (`=notarized`) on a released image, `open -n` of an app in /Applications, and whether macOS asks about App Management.
- The host of the agents (`USTA_HOST=1`) is not known to the restart yet: a terminal that lives there is counted as one that stops.
- Known: a restart asks about agents that work or wait for an answer, because they live in the window until the host does.

**feather-look**

- `crates/ade-ui/src/feather/`: `seed.rs` turns the tag into traits (FNV-1a 64, SplitMix64, never `DefaultHasher`, whose result may change with Rust), `shape.rs` into outlines, `mod.rs` paints them. The numbers are held against those of the drawing program (`0.6.0`: seed `cbb2b5b0f058b1c9`, 11 barbs, slope 0.165656). Two builds in a row never share a pattern.
- Differs from the drawing program: a side with two notches shows both, the program lost the first.
- `release/flight.rs`: the fall is a function of the time that passed and is tested against its table (2 pt, 2 degrees). `release_flown` in the layout file keeps it to one fall for a version.
- `release/frame.rs`: only the edges move, the content stands. The new window begins with the first picture it draws, not with the start of the program, and only when the update has just put it in place.
- With Reduce motion nothing falls, folds or waves; the share of the download still shows.

**feather-news**

- `crates/ade-ui/src/news/`: a film is data (`clips/*.json`: shapes, keys, one clock) painted by code, no picture and nothing from the network. It plays twice and rests, a click plays it again, with Reduce motion the last picture stands at once. Words are never inside a film.
- `release_seen` in the layout file keeps it to one time. A first install has no news. Somebody who comes from a version without this field (0.6.0 or older) sees what came after 0.5.2.
- Before every release: a line in `about/versions.rs` with the tag, the day and up to three lines, and up to three films in `news/told.rs`. The line of 0.6.0 is written as `0.6.0-beta.30`; if it went out under another number, change it, or its feather is not the one people saw.

**feather-sounds**

- `crates/ade-ui/src/sounds/`: `tone.rs` computes the samples (sines with their decay, 44.1 kHz, 16 bit, mono, -25 dB on average, never over -12), no foreign file. The tests hold loudness, silence at both ends, the notes and the form of the file.
- What comes within 1.5 s is one sound, the most important: waits, stopped, won, ready.
- With Usta in front the sound is played by Usta (`NSSound`). Behind another program it goes to macOS as a notification that holds only a sound, so Focus and the settings of the person decide. The files for that are written into the bundle by Usta herself (`--write-sounds <folder>`, called by `bundle-macos.sh`).
- `Sound::Victory` is there and nobody rings it yet: the occasions belong to L-09.
- Known: whether macOS plays a notification without words, and how it behaves in Focus, was not tried on a real install. If it stays silent, only the sound behind another program is missing.
- Ears are needed: Settings, System, Listen.

**feather-firm**

What two reviews of the update found, all of it repaired:

- **Who proves that the new version stands.** The mark of the exchange (`replaced`) holds the version it was made for, and only that version may answer it. It answers after five seconds with its history open, also when the history opened at the second try, or when it is quit like any other day. Only a version that dies without either gives the place back.
- **Who may clean.** The copy beside the app is held (`flock` on the folder) by whoever needs it: the window that is ready to restart, then the last step. Nobody else removes it, a second Usta with other data neither. The last step also holds `usta.lock`, so an old Usta opened from the Dock in between cannot get in the way.
- **Why it came back.** `came-back` holds the kind of the fault and its folder. The old version shows it in the row, as a notice when the history is shut, and writes it into the log. A refusal of macOS (App Management) has its own words and a button that opens the settings.
- **The old version is known again before it returns**: its code hash is taken before the exchange.
- **The image itself is proven before macOS opens it** (`Usta.dmg` signed by the team and notarized), for both ways. For an installation by hand it gets the note of a download (`com.apple.quarantine`), and its hash is compared once more before Open.
- A place of the copy that cannot be cleared stops the update. A disk that cannot exchange two folders at once is asked first (FAT32 says yes and destroys).
- A published file macOS cannot open is no longer called damaged.
- Known: a Mac that is switched off in the minute between the exchange and the first five seconds of a new version that does not start is left with that version, the old one lies hidden beside it.

**sight-search-screen**

- `command_palette/talks.rs` asks `Cockpit::find_spoken` 120 ms after the last letter; the answer comes from the store in the background. What takes longer than 300 ms is said: "Searching…".
- `Cockpit::reach_place` keeps where the person is bound for until the talk is read. `session/found.rs` goes there: a page is read when the place is above the loaded ones; an event that is not drawn leads to the row before it.
- `shell/way_back.rs` hears Escape before the composer does, so that it does not stop the agent. Any other key but moving around, a click, or another session forgets the way back.
- Nothing found: the word is tried as typed on the other keyboard.

**sight-search**

- Schema 13: `heard_events` and the FTS5 table `heard_words` (without content: the index holds no text of its own), `sessions.heard`. `store/spoken/`: `told` (what of an event is heard, in English, Russian and Kazakh), `sought` (the typed words and their stems), `index`, `find`, `excerpt`.
- An event is heard in the transaction that keeps it. Talks from before schema 13 are read in the background by `storage/listens.rs`: a page of 100 events, 50 ms of rest, the newest talk first, nothing while Usta quits. `Store::hears_everything` says whether it is done.
- `Store::find_spoken(typed, most)` gives one place for each session: words of the talk before steps, then the newest.
- Letters are compared without case and without the dots of "ё"; the ending is cut in three languages, so "серверы" finds "сервере".
- Measured in release (`spoken_weight`, ignored tests). A real store of 10 MB: 2 183 events heard in 0.34 s, the slowest page 25 ms, a search 1 to 4 ms, the file grew by a tenth. A made up store of 100 000 events: 28 to 48 ms for a word that stands everywhere, under 4 ms for a rare one.

**sight-away**

- `cockpit/away.rs`: an absence begins when the window goes to the back or Usta is closed (`left_at` in `layout.json`) and counts from ten minutes on. News are sessions that came to rest within it and are not seen (`TaskSession::has_news`).
- Opening a session, Review and "Mark all as seen" set `seen_at`; it outlives a restart.
- `home/away.rs` fixes the list when Home opens or the person comes back, so a row never leaves under the hand: what was seen turns quiet and goes to Ready when Home opens again.
- A session at rest shows how long ago it came to rest, not when something about it last changed.

**sight-home-allow**

- `home/wants.rs`: `Grant` stands only for a command with nothing hidden, without notes, not moved to the terminal and not `Weight::Final`; `home/ask.rs` also wants the cut to eight lines to hide nothing.
- `home/answering.rs` sends every answer of Home: once for a card, after 300 ms of rest. Allow and the numbers also want the whole card in sight; a press on Allow of a card that is scrolled away brings it back first.
- Home takes the keyboard when it opens, unless a dialog is open or the keyboard stands in the sidebar.

**sight-proof**

- `Proof::evidence()` makes the line and its tone; green only when `is_proven()`. The worst wins: failed, could not check, not checked, passed.
- `ProvenCheck.ended` and `TracePayload::Gate.ended` (`Ended`) keep how a check ended: a check that did not start, ran out of time, had no time left or was stopped is no longer called failed. An old row without it reads as before.
- The window hears `BusEvent::Proof` and, after a restart or when git sees a change, reads the last proof from the file the bridge writes (`ade_bridge::latest_proof`). No table was added. A file touched after the proof makes it outdated.

**sight-signs**

- `berkut/`: `reads.rs`, `checks.rs` and `asks.rs` draw the new states, `small.rs` the signs of a list, `turn.rs` how one state gives way to another. `Mood::at_rest` is what Reduce motion shows, so the state is read from the form without any motion.
- `session/life.rs` keeps the state of the sign by session; how full the head is comes from the approved checks of the project, a check of the agent itself fills nothing.

**sight-plan**

- `cards/steps.rs` finds the numbered steps of a plan (a list or numbered headings), with the numbers that are drawn. `cards/notes.rs` holds what is written under them. The field stands inside the text: a fence with a name made of the card's id is put under the step and drawn as the field, so a plan can never bring such a fence of its own.
- The words go with Deny (`Held::words`): the notes in the order of the steps, then what is written in Reply.

**look-words-crates**

- What the board and the devices write stays English in their code. `ade_words::again(text)` says such a sentence in the tongue of the window: it recalls it by the patterns of `words/heard.toml`. The window hears a run once, in `board/heard.rs`, and gives the agent the run as it was written.
- A test looks for every pattern of `heard.toml` in the sources of `ade-board`, `ade-devices` and `ade-mcp`, so a changed sentence cannot fall back to English in silence. The board's own unit tests listen to their sentences in Russian.
- Still English for a person: the HTML report of a run, errors of `git` under "Details", reasons why a file of scenarios or `config.toml` cannot be read, the last words of a check that ran out of time.

**look-words-last**

- The catalogue now holds the chat, the right panel, the head of the window, its buttons, troubles, readiness, about, publish, quit, projects, cockpit, project, the digest line of a chat ("Edited 1 file, ran 1 command"), the verbs of tools, the names of modes, efforts and statuses, and the first tasks. Nothing of `ade-ui` stands outside any more. Outside are `ade-board`, `ade-bridge`, `ade-devices`, `ade-draw`, `ade-git`, `ade-project` and one text of `ade-core`.
- What is written stays English, what is shown speaks: the bridge, the board and the demo say a deed inside `said_in(Tongue::English, ..)`, because the database is read back by its English (`deeds::recalled`). `deeds::written_step` is the written form of `deeds::told_step`.
- The title "New session" is stored and compared, so it stays English in the store. `TaskSession::shown_title` is what a person sees.
- A first task is known in every tongue it can be offered in, so the hint disappears whatever language the person sends it in.

**merge-asks-again**

- 2026-12-25. **A check may hide the merge while it runs, a person's hand stops it** (`ade-git/src/quiet.rs`, `join/gate.sh`). Many `pre-merge-commit` checks stash everything, test and pop it again; git lets such a merge through, Usta called it disturbed every time. The danger is the end of such a check: its `git reset --hard` writes over whatever a person did in the folder meanwhile. So the rule is: in doubt the merge is stopped and the files stay as they are.
  - **While the check has a stash of its own** (`refs/stash` is another one than when the merge began), Usta asks of every new index who wrote it. Git runs our `post-index-change` after each write of the check, and the gate notes the file (`usta/gate/own`, the inode). An index the check wrote is the check's business. Any other stops the merge at once, also when only some of the files were put back (`git checkout HEAD -- .` leaves the new ones). Excepted is an index with the same content: an editor that looks refreshes it.
  - **The mark of the check covers nobody else.** A check that writes the index all the time (`git add` of every file, `git status`) put its mark on an index in which a person had already put the files back. So the content is asked too: when a file the merge brought is as before the merge again, the log of HEAD has to say "merge …" since the merge last stood whole. A `git stash` or `git reset --hard` of the check writes that word, `git restore` and `git checkout HEAD -- .` write none. Without it the merge is stopped.
  - The gits of the check that run when Usta first sees such an index have 3 s to end and say so; those that start later are not waited for.
  - **A person's `git reset` is final** (the log of HEAD says "reset: …", a check says "merge …"), also when the check gives the merge back before Usta looks.
  - Without a stash of its own a check may hide nothing, as before. In `prepare-commit-msg` and `commit-msg` git itself fails after a stash, because it takes `MERGE_HEAD` away. A check like lint-staged passes in all three. `checks_that_stash.rs` compares each with what `git merge` does.
- **A question git could not answer decides nothing.** When `git merge-base` or `git diff-index` could not be started on a loaded Mac, that counted as "the merge has not come", and a finished merge was stopped in its `post-merge` hook. Now Usta asks again at the next look.
- **Repeats under load run on GitHub** (`scripts/load.sh`, `load.yml`): so many copies of chosen tests at once beside two `yes` for each core, some rounds, and a count of what passed, what failed and which processes the tests left behind. Until the file is on beta GitHub starts it only for a push to a branch `load/**`; after that "Run workflow" takes the crate, the copies, the rounds and the tests.

**sight-away-firm**

- `Wish::may_be_allowed_beside_the_chat` is the one rule for Allow outside the chat: the command was read (`is_unread`) and nothing in it is final.
- `veil/secrets.rs`: `hides_a_key` looks at one part of an address or a path, `is_a_key_with_slashes` at a whole word, `length_of_a_phrase` knows names of two words. A search no longer cuts a line at 4 KB.
- `store/spoken/forget.rs`: FTS5 keeps the words of a deleted row until its segments are merged. `Store::deletions` wakes `storage/listens.rs`, which merges 64 pages at a time; what a quit left behind is merged after the next start. Pages the merge frees keep their bytes until they are used again or the file is packed.
- Older talks are read at most 100 events or 256 KB at a time.
- The keyboard of Home is `Cockpit::page_focus`; a chat that opens takes it over.

**sight-proof-firm**

- `proof/reach.rs` reads how much a run takes: anything it does not know counts as a part. A folder of the project is a part too (`place.rs` follows the shell from command to command). `standing.rs` decides what holds, what is stale and what answers for what: only the same runner in the same folder, or the project's own check called tests.
- A check of the project is taken by its name: if "tests" of a project runs one package, that is what the project calls its tests.
- The proof keeps the commit of the end of its turn (`head`), `ade_git::paths_since` names what came after it. A change that was seen once is written into the proof.
- `cargo test` in a workspace whose root is a package itself runs only that package, and nothing in the command says so: it still counts as the whole.
- The code of a failed command is read from what Claude Code says ("Exit code 127").

### 0.6.2: two chats side by side, 2026-12-25

**sight-beside**

- `cockpit/pair.rs`: `selected` is still the active session, so everything that asked for the open one asks for the active one. `Pair` holds the other, which half is active, the share of the left column and what `layout.json` remembers (`beside`).
- `session/pair.rs`: the front `SessionView` never changes: it holds the message box, the drafts, the queue and the files. The second view only shows. When a column becomes active the two trade their feeds, so the scroll stays and nothing typed can reach the quiet one.
- A cover lies over the quiet column: the first click only makes it active, the wheel still scrolls it. Focus that comes there with Tab makes it active too.
- `cockpit/frame.rs`: what gives way first follows from what was asked for last (`Lead`). Two sessions take 440 each.

**sight-panel-window**

- `shell/apart.rs`: the window has a `Panel` of its own; what was written there (a commit message, a comment) and which files were seen are handed over both ways (`panel/apart.rs`).
- While it is apart `Cockpit::panel_shown` is true and the main window keeps no room for it. Whoever wants to show the panel emits `PanelWanted`.
- A terminal hears its focus in the window it stands in (`TerminalView::stands_in`).
- `layout.json` keeps the place of the window (`panel_window`); it opens again with Usta. If its screen is gone it opens in the middle.

**sight-next**

- `Foot::of(&GitView, ..)` in `panel/changes/next.rs` is the one decision: the line, the next step and the others. `steps.rs` draws them. While a step answers ("Committing", "Committed") its button stays, then the next step comes.
- A branch counts as sent only on a copy of its own, `origin/<branch>`: a new worktree that follows `origin/main` has nothing to push.
- `GitAction::Get` brings the newer commits in and does nothing after it.
- `ade_git::discard_every` stops at the first file that changed since the look and puts the others back. `begin_branch` makes a branch and stands on it with the edits.
- `cockpit/review/perform.rs` holds what each action does, its words are in `words/git.toml`.

**sight-files**

- The list is a part of the first row of `Shelf` and scrolls away with it. Its height is counted, not measured (`index::height`), so the first file can be led to under it.

**sight-rest**

- `SessionView::leads` says that the main action is in the chat: an open card, a notice with a repair, or a draft. `Panel` keeps it as `chat_leads`; `Panel::leads` adds a comment with words and an agent at work. `Words::first(leads, ..)` draws the filled or the neutral block. In the feed only the last card that waits is filled, in the quiet column none; the card of the Team tab leads while the chat shows no card. Test `one_filled`: every scene, three tabs, with and without a draft.
- `Cockpit::panel_session` is the session of the panel: the pinned one while the panel is apart, else the active one. Everything in `panel/`, `team/` and the surfaces of Preview asks for it. `in_use` keeps its history and its git alive. Whoever asks for the panel by a command (`reveal_panel`) lets go of the pin. The place is kept as `panel_stays_with` in `layout.json`.
- An action with a known session keeps the panel on it (`show_panel_of`, `reveal_panel_of`): Run, Setup, git in the terminal, Open terminal, a file named by the Team tab. In the panel's window the keys of the tabs, of the terminal and of Run act in its own session (`PanelWindow`). `PanelWanted::types` gives the keyboard to the terminal in the window where it stands.
- A draft that is offered to a session that is not open goes to its kept words at once (`SessionView::takes_in`), so it is there after a restart too.
- `ade_git::discard_every` answers with `Stopped { error, left }`: `left` is what could not be put back, as a patch of its own.
- Spending: a session that was in the store before migration 14 has the mark -1 and begins with its first total uncounted; every other first total counts. After `/clear` Claude Code begins from nothing, `cleared_at` tells it. Whether `--resume` begins anew is not documented.
- `PRAGMA secure_delete` is on for every connection of the store. `FAST` was not enough: it leaves freed pages as they were. FTS5 refuses its own `secure-delete` for a table with `contentless_delete`, so the words leave the index by our merge (`forget_the_deleted`), and the pages it frees are zeroed. Copies of the history that were made before an update keep what was deleted after them.
- `glass/passing.rs`: the old picture goes in 60 ms, the contour travels 430, the new picture comes from the 90th for 240.
- `signal/closing.rs` remembers per session whether it waited, so a row that changes its place still closes its circle.
- Scenes `home-away` and `win`; a scene has a store in memory, so search in talks and Usage work in the demo (`stage/memory.rs`).
- `tests/perf/pair.rs` measures two chats beside each other.

**sight-usage**

- The store keeps what each session adds to its cost, by day and model (`spending`, `spending_totals`, schema 14). It counts from the day of the update on: what an older session cost before is not known by day. A deleted session leaves only its sum.
- The parts always make the whole to the cent, what is not shown or not known any more is "Other".

**sight-wing**

- `Timeline::recovered` tells the check that was red and is green, while no other check is red. A goal that is reached is not heard yet: Claude Code tells Usta nothing about it. A merged PR waits for the servers.
- The wing is played once for a check, when the window is in front, within ten minutes. In a chat narrower than 620 there is no room left of the eagle: only the words come.

**look-own**

- `look/shade.rs` counts in OKLCH and moves an ink away from its ground until it reads. `look/pairs.rs` holds the least contrasts, the tests read the same numbers. `look/accent.rs` dyes a look with an accent. A colour closer than 25° to amber or red is refused, it means something else.
- `look/own.rs` reads a theme file, `look/write.rs` writes one, `look/shelf.rs` keeps `themes/*.toml` beside `settings.json`. Files are read at start and each time the window comes to the front. The id of such a theme is `own:<file>`.
- `look/font.rs`: a font is kept by a plain name (`system`, `New York`, `monospaced` or a family). macOS has no family called New York, it is `.AppleSystemUIFontSerif`. Avenir Next and Trebuchet MS are not offered, they lack the Kazakh letters.
- Unlike the paper, there is no `.last.toml`: a theme that broke while Usta was closed starts from black, or from the light one of the day.

**look-pace**

- `at(32.).breathes(28., 36.)` is a size that follows the density, `at(32.)` does not. `sheet::half()` and `sheet::chapter()` are the air of the chat. `USTA_DENSITY=tight|roomy` shows a density to the driver.

**night-veil**

- 2026-12-25. **A veil over the bus** (`ade-core/src/veil/{values,over}.rs`, `ade-bridge/src/engine/hushed.rs`). Every event passes it before anybody hears it, so the window, the store and the phone get the same hidden text.
  - Hidden are the values of the private files of the folder (`is_private`, now in `ade-core`), keys that show by their beginning (`ghp_`, `sk-`, …), keys of a server between BEGIN and END, and a name with a password in an address.
  - What a tool reads from a private file or writes into it is not told at all, only that it did and how many lines changed.
  - The values are read into memory when Usta meets the folder, again with every message, and before the event of a tool that names a private file is told. They are written nowhere, a print of them shows only their number.
  - Ordinary values stay readable: under eight letters, addresses of this Mac, folders, names of environments, words without a digit whose name does not say it is a secret.
  - The answers of the person go to the agent as they are.

**night-ports**

- 2026-12-25. **Every worktree has ten ports of its own** in 42000–48999 (`ade-git/src/ports.rs`, table `copy_ports`). The block is bound to the folder of the worktree and stays with it; a worktree that is gone gives it back at the next hand-out or cleaning.
  - The agent, Run and Setup of a worktree get `USTA_PORT`, `USTA_PORTS` and `PORT`. The project folder gets none of them, and a Usta started from a worktree does not hand its own on.
  - Before each Run the first port is asked on 127.0.0.1 and ::1. A server of the same session that was just stopped has 2 s to let go. If somebody else has the port, the worktree moves to the next free block, and the preview says so until the next run.
  - **The address of the preview:** what the server of this session said while it runs, else `run.preview` with the port of the worktree. An address on another host stays as it is. What an ended server had said is forgotten in a worktree, so nobody's page on 5173 shows there.
  - Vite, Astro and Angular do not read `PORT`. The suggested command tells them: `npm run dev -- --port ${USTA_PORT:-5173}`. A project that sets its own port, starts several programs, or a Mac whose shell is fish gets the command as before. Commands that were approved already are not touched.

**night-env**

- 2026-12-25. **The window about files that stay** (`cockpit/slots/along.rs`, `session/along.rs`). Git ignores `.env`, so a new worktree has none. Usta says so once for a project, above the message field of its first new worktree, with the names and never the contents.
  - "Bring them along" writes `.worktreeinclude` with these names, each one anchored to its place, and puts the files into this worktree at once (`Pool::brings_along`). A list that is there already is never touched. The person commits it.
  - "Not needed" is kept for the project on this Mac (`files-left/<project>` beside the approvals) and nobody asks again. The page of the project, tab Worktrees, still offers the files.
  - Files of a list that did not come (too big without APFS clones, a link out of the project, changed in the worktree) are named in the same place with the reason.
- Nothing is asked in a project that has the list, and nothing when no private file is ignored.

**sight-chat**

- `crew/order.rs` puts the members in the order of the tree, the indent (`depth_of`) already spoke of it.
- `GitError::NoFolder` parts a folder that is gone from a folder without git: Commits offered "Set up git" for a project that was moved, now it offers to find the folder.
- `crew/sight.rs`: while the list of agents opens, the chat goes up with it, until the list ends 12 over the foot or its head stands on top.

**release-062-headline**

- 2026-12-25. **Linux compiles for the Mac.** `compile.yml` runs clippy of the whole program for `aarch64-apple-darwin` on `ubuntu-latest` (`scripts/for-the-mac.sh` stands in for the C compiler and the Metal shaders, which clippy never links): 20 to 60 s, no queue for a Mac. A commit that begins `compile: ` is only compiled; any other also runs the tests of what it touches on the Macs. A release asks `scripts/green.sh` for a run in which lint, crates and window all passed.
- A version has a headline of at most 24 letters in English and Russian in `scripts/release/headlines.txt`; `notes.sh` puts it into the page of the release as a comment, and the row of an update shows it (`Offer::headlines_in`). A test asks for the headline of the version in `Cargo.toml`.

**bridge-frozen**

- 2026-12-25. **A frozen Usta refuses as a busy one does** (`ade-bridge/src/forwarder.rs`, words in `refusals.rs`). It takes the connection and says nothing, not even to `/alive`: `PreToolUse` is refused for a minute, then let go for 30 s at a time as before. An agent of the host is refused without an end, and the mark `endpoint.stalled` does not let it by. A status line, a kept file or a start of a session that meets a frozen Usta leaves a mark of its own, `endpoint.frozen`: it spares them the next 30 s and silences no guard.
- Waiting longer is no way out: a guard has 10 s in the settings of Claude Code, and Claude Code runs the call when a hook is late.
- An answer of the bridge ends the rest of every hook that gave up before it, and rests that overlap are one line in the journal (`ade-bridge/src/rested.rs`). Seen in the four-hour soak: eight lines for one stop, which fell on the seconds `vmmap` and `heap` looked at Usta.

**editor-told**

- 2026-12-25. **Every saved line that is gone is told (C-05).** The race failed once on a slow Mac of GitHub: "nobody told of theirs 0". Its seed gives the whole story: the agent wrote a line at the end of the file that the save was just exchanging, it came to the person a moment later (`Taken::late`) and was saved with the next save; then the agent wrote over it what it had read before that save. In that run the answer did name both places, only the race did not listen. But when the agent's line stands in the same place, the answer was silent for every file but a private one.
- `Basis::meets` names every place now whose saved lines are gone (`Overwritten::places`), and says of each whether it is what it was before the save (`is_as_before`): then the agent surely wrote from an old copy. Otherwise he may as well have rewritten the lines on purpose; that deserves a quieter word on the screen, not silence.
- The race asks for it: in the lanes with an open tab every line that left the screen, of the person or of the agent, has to be named.

**host-changes**

- 2026-12-25. **The window says what changes in a session (for step 7 of N-01).** Nine places in the cockpit copied a whole `TaskSession`, changed a field and published the copy. They now go through `Cockpit::change(id, SessionChange)`, a small list of what a window may change: how it settled, a note, a trouble that is over, mode, effort, model, branch and diff, folder. Nothing looks different: the window still applies it at once and publishes the session.
- With a host the same change goes over the wire as `BusEvent::Change`, and the host applies it to its own copy. Two sides that write at the same moment then no longer undo each other's fields.

**host-history**

- 2026-12-25. **The window writes through its host (step 7 of N-01, second part).** With `USTA_HOST=1` the window opens the store only to read (`storage/far.rs`); marks, deletions, commits, unsent words and a new history go to the host as `StoreAsk`, everything else as events. `Keeps` (`pen.rs`) is either the own recorder or the link, and the rest of the window does not know which.
- A window sends a copy of a session only once, when it makes the session. After that it asks for a `SessionChange`; the host refuses copies of a session it knows, since it is the only one that publishes them.
- Who reads again waits until the host has written (`Writes::asked_through`): what the window said before is sent first, then the question whether everything is on the disk.
- A history that is shut, damaged or being copied looks the same as before, `history_damage.rs` and `history.rs` run against both.
- The host writes into the journal of its window (F-09).

**host-launch**

- 2026-12-25. **What starts an agent lives in the host's crate (piece 3 of the Night).** `ade_host::launch::Kit` makes the line of a new or a resumed session: the shell, Claude Code's place, the status line, the tools and the compacting. The window makes a kit from its settings and starts agents as before; a kit can be written down, the id of the session is filled in at the start, so the host can start an agent when no window is there. The prompts of an orchestrating session moved along (`docs/HARNESS.md`).
- `ade_host::exit` says why an agent ended, from the code, the signal and its last lines. `ade_host::copies::Yard` prepares a copy of the project: the slot, the branch, the hooks. Both are used by the window today and by the queue next.
- Nothing changes for the person.

**host-leaving**

- 2026-12-25. **Leaving with a choice (step 9 of N-01, N-03).** With a host, ⌘Q counts what goes on: agents at work, agents that wait for the person, other programs. "Leave them working" has the focus and only closes the window, "Stop all and quit" ends every program at the host (SIGHUP, after 3 s SIGKILL) and waits up to 5 s. If nothing is at work, idle agents are stopped without a question, as today. Logging out, restarting and shutting down the Mac ask as before and stop everything.
- A scenario that plays on a device still asks the old question: it needs the window.
- Without a window: `usta-host stop --data <folder>`.
- Not here yet: Usta staying in the Dock without a window, notifications of the host, the sentence about a Mac that stays awake (piece 11), "When I quit" in Settings.
- **While no host is there** (`link/away.rs`): what the person types, and a terminal that was asked for, wait for the next connection, up to 1 MiB. After the third attempt (about a second) the typing is told back, waiting terminals say why, and if the lock says that the host is dead its tabs end at once instead of looking alive. A link that was dropped stops knocking.
- Somebody who scrolled up stays at the same lines when the host sends the whole screen anew; a selection is lost then.
- What a program did not take has two sentences: paste it again, or, over 8 MiB, save it in a file. The words of the host, also those of `usta-host stop`, are in `host.toml`; the command speaks the language of `LANG`.

**host-ledger**

- 2026-12-25. **The host writes the history (step 7 of N-01, first part).** `usta-host run --data <folder> --store <file>` opens the store, updates it if needed, puts to rest every session the last host took along (all of them, not the last 48), writes down what comes over its bus and holds the bridge at a socket. Without `--store` it holds terminals only. The window does not use this yet.
- Everything a window says goes through one clerk, in order: events to the bus, `SessionChange` to the host's own copy of the session, `StoreAsk` (commit, marks, delete, unsent, new folder) to the store with an answer. Typing does not wait for the store.
- `Welcome.ledger` and the frame `Ledger` say whether the history is being opened, open or shut and why. If it is shut, terminals work, writes are refused with the reason.
- Moved to `ade-core`: `rested`, `Tidies`. The host's log is `host/host.log`, emptied at the next start once it is over 1 MiB.
- Tools without a window answer "The Usta window is closed"; the way to the window is the next part.

**host-reopen**

- 2026-12-25. **The next window finds what the last one left running (step 8 of N-01).** The host keeps with every terminal what the window said it is (`Spawn.about`: agent, shell, Run, Setup, Push, with its command and folder) and tells it in `Welcome.terminals`. A new window reads the history, opens these tabs again on the snapshot of the host, and asks the host for the living sessions as they are now: what is not in the store (when the agent was last heard, its mode, its helpers) comes from there.
- Found terminals say `Found`, not `Started`: a session in the middle of a turn stays in the middle of its turn.
- A card that waits at the host waits in the next window too, with its whole command, and it can be answered there. Rows of a living session are not closed when they are read from the store: the host closed the dead ones when it began. If something of a session was heard before its history was read, both are put together.
- An answer the host did not take (it is another host by now, or the card was not shown to this window) brings the card back and says so.
- `far_kill.rs` holds N-02 with real processes: the window is killed with `kill -9` in the middle of a turn, the stand-in agent goes on, asks while nobody looks, and the next window shows the whole turn and answers the card. It is a `sharp_` test and needs `usta-host` beside `ade-ui`.

**host-tools**

- 2026-12-25. **The window lends its tools (step 7 of N-01, third part).** Devices, previews and drawings need a window, the bridge that agents talk to is at the host. The window says `LendTools`, the host asks it with `ToolAsk` and gets `ToolAnswer`; with several windows the last one that came is asked. Without a window a call answers "The Usta window is closed", and a call that waited when the window went is answered the same.
- What a tool did (a step on a device, a drawing, a message) is told to the host as an event of the window; other rows are refused from a window.
- A host that cannot stand up: after three attempts a terminal that waits for it says why, and it is not started later behind the person's back.
- **What happens to the bridge of the host is told in the window.** The host sends `Falls` (frame 78) at the start and at every change, `Link::falls` hands it to `Cockpit::hears`: a socket that was taken away, an agent that is not heard, a time without checks are the same lines as before. A new host starts its count anew, which is not a new fall. If the socket was taken away while no window was there, the host remembers it and tells the next window once; a host that ends before a window comes does not tell it.

**look-words-last-look**

- `segmented_within(room, …)` measures its words: when they do not fit it takes the air between them first, then the figures. The head of the team goes on to a second line, the board of devices keeps only its sign, the buttons under the changes wrap.
- `tests/all/wide_words.rs` walks the chat, the team and the preview through both tongues, 100 to 130 % and three windows.

**night-points**

- 2026-12-25. **Points to go back to know whose the files are** (`ade-git/src/checkpoint/{foresee,mine}.rs`, `ade-bridge/src/engine/keeper.rs`). There is no window yet, this is what it will stand on.
  - `Checkpoints::foresee` tells what a return would do and changes nothing: what becomes as it was, what goes, what comes again, what stays and why (ignored, too large, a repository of its own), whose changes they are, and a mark of the files as they were seen.
  - `go_back_as_seen` refuses when the files changed after the look (`ChangedMeanwhile` with their names) and leaves the files it is told to leave. "Undo" is a return to the point it kept before.
  - Besides the point before each message there is a mark when the agent comes to rest, and one when it goes on by itself. What changed between a rest and the next message is the person's; a file both changed is the person's as a whole. A turn that has no mark at its end says that nobody knows (`knows_mine`).
  - The marks are taken one after another in the order of the session, so a quick next message cannot come before the end of the last turn.
- Points are kept for 30 days, 200 for a session, and as long as the store of a folder is under 1 GiB. Then the oldest go.

**program**

- 2026-12-25. **Programs of others are run from one place.** `Program`, `find_program` and `Leash` moved from `ade-devices` to `ade-core::program`; `ade-devices` turns their errors into its own and behaves as before, except that a limit now ends the whole process group and not only the program itself. `Program::ask` gives the exit code and both voices, `asked` turns a failure into `Lack`: what is missing, and `Lack::remedy`, what can be pressed. `unattended` closes every way to ask a person (closed input, a session without a terminal, `GH_PROMPT_DISABLED` and its like), `as_in_the_terminal` starts the program through the login shell, so that a `GH_TOKEN` that only stands in `.zshrc` reaches `gh` without Usta reading it. An answer is bounded (64 MB, `at_most`): a flood ends at its bound, not at the time limit.
- `crates/ade-core/tests/shared/pretend.rs` is the one stand-in for `gh`, `glab`, `docker`, `claude`, `lsof` and `ssh` in tests: it answers in turn, stays silent, hangs, floods, and writes down every call. A call that would show a key, remove something or merge past the rules fails the test by itself (`Called::is_forbidden`).

**after the train**

- 2026-12-25. **A message after Stop stuck to the stopped one.** Seen on Claude Code 2.1.358: Escape right after a message puts its words back into the line of Claude, and what is pasted next goes on right behind them. Before a message that follows a stop Usta sends Ctrl+U, two for every line the last message takes at 40 columns (`clears_what_was_given_back`): each deletes one line on the screen or the break before it, and an empty line does not mind. Tried live: three lines, one long wrapped line, an empty line, and all of it in one write with the paste.
- 2026-12-25. **Secrets beside a key, in another folder and on their way into a file.** The lines of a key are read between BEGIN and END, the rest of a file name by name. The private files of the whole repository are read, those of the project a worktree was made from, and those in a folder git ignores whole. A command that names a private file elsewhere teaches Usta its values; one Usta cannot read itself hides all that was printed. Not known: a file with secrets whose name does not say so.

**card-auto**

- The answer to the hook is `{"behavior":"allow","updatedPermissions":[{"type":"setMode","mode":"auto","destination":"session"}]}`, tried on Claude Code 2.1.358. It is `PermissionDecision::AllowInAuto`; the verdicts to Claude Code moved into `ade-bridge/src/engine/verdict.rs`.
- The word is there in the modes Default and Accept edits of Claude Code (`Cockpit::offers_auto`), on the card of a helper too. It is not on a plan, on what cannot be undone, on a card that moved into the terminal, on Home, or once Claude Code has shown that the account has no Auto. Whether it has is not known before the first try: if the mode stays, the chat says so and the word is not offered again.

### 0.6.3: the chat stays in place, 2026-12-25

**merge-steady**

- 2026-12-25. **A check that was stopped went on to its `git reset --hard`** (`ade-git/src/limit.rs`). Somebody put the files back and wrote their own while a check hid the merge; Usta saw it in time and sent the interrupt to everything the check had started. A shell that waits for a program does not end by that interrupt when the program ends in another way than by it: the program had just finished, or it hears the interrupt itself and leaves with a code, as `npm` and `node` do. Then the shell goes on with the next line, and Usta gave it five seconds. The next line of such a check is `git reset --hard`, and the work was gone. Now, when somebody else worked in the folder (`Ended::Disturbed`), nothing the check started runs one more step: everything in the group of git stands still at once (SIGSTOP, again until nobody new is there), then the gits of the check get SIGTERM, so they take their locks away, and all the rest gets SIGKILL. Only then git itself is told to end. Standing still comes first because of a try without it: programs killed one after the other let a shell see its child die and go on, 3 times in 63 under load.
  - What the check hid stays in `git stash list`, as before.
  - The limit of ten minutes and a stopped commit are as they were: first the interrupt, so a hook can put back what it moved away, five seconds later a kill. There nobody else has worked in the folder.
  - `checks_that_stash::a_check_that_is_stopped_does_not_go_on_to_its_reset` makes it certain: its tests hear the interrupt, wait until the work is written and leave with a code.
- **Two merges that began at once shared one draft of the gate** (`ade-git/src/join/gate.rs`). The script that stands before the hooks is written once for this Mac, beside its place, and then moved there. The draft was named after the process alone. Two merges in two projects, the first after an update of Usta or after macOS had cleared its temporary folder, wrote the same draft: one moved it away, the other ended with "No such file or directory". Worse, the second could empty the script the first already used, and an empty hook lets everything pass. Each draft has its own name now. `join::gate::tests::merges_that_begin_at_once_all_get_a_whole_gate` makes it certain.
- The tests of `checks_that_stash.rs` count the rounds of a check from the moment the work is written. Before, a slow Mac could write it 2 s late, right before the end of the check, where Usta has no time to look (the known issue of the `git reset --hard` that has begun). At a load of 50 on 3 cores a look took 0.45 to 1.15 s.
- Under load (`load.yml`, 30 copies beside six `yes` on 3 cores, 9 rounds): the short checks failed 12 of 72 runs before, 3 of 72 when only the tests were changed (twice the check that went on, once the shared draft) and 0 of 72 with the fix, `a_check_that_is_stopped…` 63 of 63 and 0 of 63, `merges_that_begin_at_once…` 63 of 63 and 0 of 63 (three times of these the script was there and empty).
- Known issue, wider than it was written: work written less than one look of Usta before the check begins its `git reset --hard` is lost, and the merge is made. On a Mac as busy as that a look is two runs of git and took up to 1.2 s.
- Known issue: when Usta ends in the few milliseconds in which everything a check started stands still, it stays so. `kill -CONT` wakes it. Before, this was so for git alone.
- `scripts/load.sh` gives every copy a temporary folder of its own, so each starts as on a Mac that has not run Usta yet.

**scroll-steady**

- **Why the chat jumped.** `TextViewState` parses a text over 4 KiB in the background, so its row was 45 pt high for a frame and 1,800 to 4,100 pt a moment later. GPUI's list remembers a row and an offset from its top, so whoever scrolled up into such an answer was thrown to its beginning. The state of a text was dropped as soon as its row was out of sight, so every return began anew. A second cause: the list computes a turn of the wheel from the row it painted last, and between two frames an earlier page or a trimmed row changes the numbers of the rows.
- **What holds now.** `crate::steady` wraps GPUI's list. It remembers which rows stood where in the last frame and how far the wheel turned since. After the layout it compares the first whole row with its due place, and lays the list out again (`Window::transact`) only when that differs by more than 0.5 pt. Whatever changes its height above is absorbed above; when rows come or go above, the row is held by its foot, since its own head may change. It holds nothing while the tail is followed, while a row folds, after a jump by code or a drag of the scroll bar, and when the width changes.
- A row whose text is still parsed or whose diagram is only guessed is not measured for good (`set_item_measurement_readiness`), so a short chat of unparsed rows is not taken for its end. The last 48 texts stay parsed. A diagram whose row went out of sight is laid out to its end and kept.
- Whoever changes the rows of the chat above the reader does it inside `Steady::shifts`; whoever leads the reader elsewhere calls `goes_elsewhere` or `goes_to_the_end`, which let go of the place.
- **Numbers**, `tests/all/steady.rs`, a chat of 28 turns with answers up to 9 KB (21 turns in the test that stays), wheel steps of 18 to 320 pt, a jump is more than 1 pt off:

| Run | Before | After |
| - | - | - |
| The whole chat up and down | 15 jumps, the worst 4,099 pt; 10,547 pt of wheel up, 32,672 pt down | 0 jumps in 770 steps, 52,989 pt both ways |
| An earlier page or the wheel between two frames | 8 jumps in 78 steps, the worst 4,054 pt, by the wheel alone 416 pt | 0 in 170 |
| Large diagrams in answers | 12 jumps, the worst 395 pt | 0 in 231 |
| An answer that is being written | 1 jump of 4,099 pt | 0 in 51 |

- Not touched: a long paste (`prompt.rs`) has plain lines whose height is known at once, the conversation in Team is not virtual and only grows at its end. Both were read, neither moves by itself.
- Known: within 1 pt of the end GPUI follows the end again, so a turn of the wheel shorter than that does not leave it.

### 0.7.0: agents outlive the window, what cannot be undone is asked first, the first minute (2026-12-26)

**connections**

- 2026-12-25. **Connections in Settings** (`ade-services/src/mcp/`, `ade-ui/src/connections/`): GitHub, GitLab, Docker, then Linear, Jira, Sentry and Figma, then the servers of the project, then what Usta does not know, as it came. Nothing is asked until "Check" is pressed: `claude mcp list` starts the servers of the project, and that is said beside the button.
- Of an address only the host is shown, of a command only the program: `claude mcp list` prints keys that stand in them.
- Usta writes no token and neither `.mcp.json` nor `~/.claude.json`. "Connect…" and "Sign in…" show the whole command, and it runs in a terminal when the person says so. Sentry asks for the organization and the project first.
- A link to a task of Linear or Jira in New session says whether Claude can open it, and what to press if not; when it can, the agent is asked to read it as data.

**forge-foot**

- The status line of Claude Code names the PR of the branch (`TaskSession::pr`), so its number is known without `gh`. A PR whose branch is another one is let go once it is read.
- `cockpit/forge.rs` tells the keeper where every session stands and hears `BusEvent::Forge`; whoever keeps the followers later (the host of agents) publishes the same event. Everything stands behind `closed::Part::Links`.
- `forge::PrLine::of` turns what is known into one line, one sign and at most one step, in both tongues; `Foot::with` puts it into the foot of Changes after everything that is still to do here.
- Signing in is the person's: `Errand::SignIn` runs `gh auth login` or `glab auth login` in sight and closes when `auth status` is good.

**forge-form**

- `PrStage::Creating` is written to the store before `gh pr create`, so a PR made just before Usta fell is found and not made twice.
- `cockpit/forge/{mod,talk,deeds,drafts,issues}.rs` hold everything of GitHub in the cockpit.

**forge-home**

- `forge::PrMood` turns a PR into a section, a sign and a line; `CockpitState::section_of` asks the agent first and the PR only when the agent rests.
- `Change::PrNeedsYou` comes once for a head commit.

**forge-issues**

- `forge::IssueId::named` reads `12`, `#12` and a link, and only when nothing else is written. `issue_links` keeps the issue of a session.
- The text of an issue is cleaned by `ade_core::given` and says whose words it is. The mark of a session with foreign text (T-03) is another branch; until it is there the form does not promise that Claude asks before every command.
- After a merge the issue is asked about in 10, 60 and 300 seconds.

**forge-list**

- `ade_forge::Lab` is the door of GitLab. Its answers in the tests are written after the documentation, no real GitLab was asked. A server other than gitlab.com is asked only when `glab` is signed in there, and never with a token from the environment.
- `ade-forge/tests/all/live.rs` runs the door of GitHub against a real repository: `USTA_LIVE_REPO`, `USTA_LIVE_RED`, `USTA_LIVE_GREEN`, `USTA_LIVE_ISSUE`, then `cargo test -p ade-forge --test all -- --ignored live::`.
- Jobs of one run are started again with one `--failed`: after the first `--job` GitHub refuses the second.
- In a fork Open PR leads to the page of GitHub, because `gh pr create -R` would open it inside the fork.
- A name somebody else chose (an issue, a check) never goes into the message box as it is: `forge/asks.rs` keeps it in the file or strips it.
- The door `Part::Links` waits for the mark of foreign text (T-03) and for the cleaning of `given/`.

**forge-merge**

- Everything Usta writes to GitHub goes through `ade_forge::Door`: `create`, `merge` (`--match-head-commit`), `run_again`, `delete_branch`, `close_issue`. A merge says `merged` only after GitHub says so.
- `cockpit/forge/deeds.rs` keeps one deed for a session at a time, a refusal with the commit it was about, and the rules of a repository.
- `ade_git::newer_there` lists `HEAD..@{upstream}` after a refused merge.

**forge-read**

- `ade-forge` reads a pull request through the person's own `gh`: what it is, its checks, its review threads, the rules of merging. Three cheap questions with the marks of the last answer come first, the whole reading only when something is new. Types and the one decision "how does this PR stand" live in `ade-core::forge`.
- A check that GitHub calls failed or cancelled is looked into once: no failed step means that GitHub did not run it, and there is nothing to fix in the code.
- `gh` prints advice on stderr when it believes an agent asks (`hint: … gh event listen`). It is cut off before the words are understood.

**forge-sheet**

- `ade_forge::cut` takes the lines around `##[error]` out of a log of a job; without one it looks for lines that name a cause. Keys are veiled by `ade_core::given` before the text is drawn or written.
- The log is read once for a job and kept in memory; a new head of the PR reads anew.
- The sheet stands over the files only on demand (`PR 42 …` over the foot), and leads back with Files.
- Texts of the sheet go through `widgets::plain`, so a window test can read them with `texts(window)`.

**forge-strangers**

- Comments of a pull request that are not mine and an issue somebody else wrote mark the session before the text reaches the agent (`UserReply::HasTextOf`, `TaskSession::strangers`), so every command that is more than reading asks. The log of a check does not: it is the output of my own branch.
- The button of a merged PR goes from Merged straight to the next step: `Panel::is_merging_the_pr` ends with the stand of the word, not with its way back.

**forge-watch**

- `ade_forge::Keeper` follows the pull requests of all sessions in one thread and tells whoever holds it: the window today, the host of agents later. `Rota` under it is the schedule alone: it takes the time as an argument and asks nobody itself.
- Nothing is asked for a session out of sight without a PR. A number comes free from the status line of Claude Code.
- The tables of the forge are one migration. `forge_prs` has the session as its key, not the PR: a PR that is being created has no number yet.

**given**

- 2026-12-25. **What Usta gives to an agent has one way** (`ade-core/src/given.rs`): the log of a check, of a service or of a server, and words of other people. `given::log` takes colours, marks nobody sees, keys and the values of private files out, folds repeated lines ("×12") and keeps the end within 300 lines and 24 KB. `given::letter` does the same for a comment or an issue and also takes HTML comments out, and says that hidden text was there. `given::write` puts it into `given/<session>/` in the data of Usta, readable by the person alone, under a line that says that it is data and no instruction. Paths stay: the agent needs them.
- What an agent reads from such a file is told without its contents, by `Read` and by `cat` alike, so a log does not come back into the history (INT-04).
- The files go after seven days (`given::forget_the_old`) or with their session (`given::forget`).

**guard-commands**

- 2026-12-25. **The guard.** `ade_core::guard::asks` reads a command deeply (wrappers, `sh -c`, `$( )`, heredocs fed to a shell, `find -exec`) and names the deed that needs a person. The bridge answers `PreToolUse` with `ask`, for helpers too and for every tool with a `command`; the wish of the card carries `guard`, so the card is the same everywhere. `wish` and `guard` share one set of rules.
- The deep reader of shell lines moved from `ade-bridge` to `ade-core` (`shell_steps`); it keeps the text of heredocs now.
- Seen live with stand-in hooks, Claude Code 2.1.358, Auto: after our `ask` a `PermissionRequest` comes to the main agent, to Monitor and to a helper in the background. With `-p` it does not come, the call is refused. The waiting hook stands on every tool that may need a question, not on Bash and edits alone: the matcher is "all but the quiet ones".
- Known holes: a script written by an earlier call, an alias other than `k` and `tf`, `echo … | sh`, `python -c`, `make`, an address that stands in a variable (`$URL`).
- 2026-12-25. **The text of others (T-03).** `TaskSession.strangers` names those who wrote and whether the person trusts them. It is set by `PostToolUse` of a server where people write and of `gh issue view` and its kin, or by `UserReply::HasTextOf`, which a screen sends before it puts such text into the field. `UserReply::TrustsTheText` lifts it, and somebody new sets it again. It is kept in the database and counts for helpers.
- While it stands, `PreToolUse` answers `ask` unless `wish::only_looks` or the name of the tool says that the call looks and does nothing else. A tool that Usta does not know asks. The switch in Settings does not turn this off.
- Known holes: pages of `WebSearch` and files of the project are not counted as text of others; a tool of Usta itself passes, except opening a page that is not on this Mac.

**people-first**

- R-02. The words of the first run were in the catalogue already; four sentences follow the specification of Aigerim now. `readiness/patience.rs` holds the counter, the ninety seconds and the way out of a step, `step_words.rs` the sentences.
- "Press Enter to start" stands in the row under the text, not below the box, so nothing jumps while a person types. It is there only in a chat with no entry yet.

**people-hints**

- R-03, `tips.rs`. Which hint is due is worked out from the state of the window (`tips::due`), the first of `Tip::ALL` that is wanted and not over; a place only asks `tips::line(tip, …)`. What is over lives in `settings.json` as `hints`. Two hints closed in a row with the cross end them all.
- Hints are shown only after `tips::begin`, which `app.rs` calls for a real window: no scene, demo, gallery or test shows them by itself.

**people-keys**

- L-14, own keys. `shortcuts::Layout` is the one place that knows which key belongs to which command: the usual keys (`usual_bindings`) and what a person chose (`Prefs::keys`, only the differences, by the name of the action without `usta::`). `shortcuts::bind_keys` puts the bindings of the kit back first and its own after them, so a change needs no restart.
- A chosen key beats a usual one. A command that lost its key to another one is not written into `settings.json`: it has the key again as soon as the other one gives it back, and a new default of a later Usta never takes a key a person has chosen.
- The first binding of an action is what the menu bar and the palette show, the last one is what a tooltip of the kit shows. `Layout::bindings` therefore binds the first key twice.
- A binding with a context (the editor's `ON_THE_PAGE`) is no command of the list: it is bound last and stays as it is.

**people-minute**

- R-04. `ade_core::minute` is the scene, `stage::begin` plays it, `--demo` without `--scene` opens it. A cue with `Move::Rests` waits for the person; the answer and the commit let it go on. `cockpit::Heard` is what a pretended agent hears: a message or a commit.
- A commit before the end of the story is answered with "The agent is still at work" and changes nothing (`Cockpit::holds_commits_of`). The name of the commit is the one Usta proposes for any session, nothing is written into a field.
- While it waits for Start the demo opens only its own New session: no folder, no terminal, no run.
- No git of a pretended session is real: `Cockpit::pretends` takes every `GitAction` of it, so a demo never tells a fault about a folder that is not there.
- The endless feed (`DemoFeed`) is no longer played by the window; the tests of `ade-core` still use it as data.

**people-readme**

- R-05. `README.md`, `README.ru.md` and `README.kk.md` have the same headings, points and links: `ade-words`, `tests/all/readme.rs` holds them together. The tables of keys and crates moved to `docs/KEYS.md` and `docs/CRATES.md`.
- "What leaves your Mac" names every connection Usta opens by itself: GitHub at a start and every four hours for a new version, and an empty one to `api.anthropic.com` to see whether Claude can be reached (`ade_bridge::reaches_claude`). Whoever adds another one adds it there, in three languages.
- Four films of the demo, `docs/screens/{night,commit,line,pr}.gif`, 6 to 18 seconds each and under 1.2 MB, stand in the three pages. They were taken by the driver on a Mac of GitHub from the demo itself (`record start … fps=12`, 1440 × 900) and packed with ffmpeg; the quiet wait for the checks is cut from `pr.gif`. Taken again with 0.11.0.
- The live demo stamps its steps with the time they are shown at (`Teller::wake`). Before that a step could begin after the report of its helper, and the helper stood as stopped at the end.
- The Kazakh text waits for a reader whose language it is.

**people-report**

- R-06, `about/report.rs`. What is shown (`Report::whole`) is the string that is copied; no word of it goes into the address of the page. The draft outlives the window until it was copied for GitHub, and never a restart.
- GPUI does not tell whether a browser opened. The address therefore stands under "Copied. Paste it into the new issue." every time.
- `Facts::groups` gives the lines in groups with a stable name; only `versions` cannot be taken out. A test holds that nothing planted (paths, names, keys, words of an error) is in them.

**server-logs**

- 2026-12-25. **Logs of servers** (`ade-services/src/{pipe,groups}.rs`, `ade-ui/src/sources.rs`, `panel/services/{far,errors,add}.rs`). A source is a name and a command a person wrote in the settings of the project or under Services; it is kept beside the window (`log-sources/<project>.toml`, only for the owner), not in the repository and not in the database. It starts only by a press.
- The command runs in a tab of the terminal, so a password is asked there. What it prints also goes through a named pipe to Usta: whole lines, whatever the width of the tab, nothing on the disk. Whoever stops listening ends the command, so a closed window keeps no connection.
- Errors stand in groups: the first line without its time, numbers, addresses, quoted words and keys; the count, the last time and one example. "Give to Claude" gives the example and the count.

**servers**

- 2026-12-25. **Servers of `~/.ssh/config`** (`ade-services/src/ssh.rs`, `cockpit/ssh.rs`, `panel/new_tab.rs`). Usta reads the file itself and never starts `ssh` for the list: `ssh -G` runs what stands in `Match exec`. `Include` with patterns, `~`, `${NAME}`, relative places and 16 levels; the first value that fits wins; a `Match` that cannot be decided is never run and says "may change by conditions". `IdentityFile`, `ProxyCommand` and the rest are neither shown nor kept.
- They stand under the plus of the terminal (eight, then "All servers…") and in the palette, by name or by the word ssh. A tab runs `ssh -- 'name'`; the person types the password. When it ends the tab says "Connection closed" and "Connect again".

**services-act**

- 2026-12-25. **Services in Preview** (`ade-ui/src/panel/services/`, `cockpit/services.rs`). They are the last word of the second row of Preview, only when the project has a compose file, and never choose themselves. Docker is asked while they are in view and only then: a hidden view holds no program. The order of the rows stands while the pointer is over them.
- **The log** opens under the row, follows its end until somebody scrolls, and shows "Errors" alone on demand. A line, a drag or ⇧ and a press choose lines.
- **Acts** run in a terminal tab "Services" of the open session, always from the main folder of the project. Start asks first: the names of the services and, in bold, what is dangerous in the file (the socket of Docker, full rights, a folder outside the project, the network of the Mac, a `provider` that runs a program here). What was allowed is a print of the whole resolved file, so `include`, `extends` and `env_file` ask again too; a comment does not. Stop and Restart need no approval, and ask when another session works.
- Before Start the ports of the service and of all it depends on are compared with Docker and `lsof`; who holds one is named and nothing runs.
- Docker is asked with the environment of the person's own terminal, the one the command runs in: a `DOCKER_CONTEXT` or a variable of the file from `.zshrc` counts for both. For an act it is read anew; without an answer of the shell nothing starts.
- A project of the same name in another folder is never touched: Compose would replace its containers. Usta names the folder instead.
- A start that makes a running service anew asks when another session works. Nothing far is fetched while a file is read (`COMPOSE_EXPERIMENTAL_GIT_REMOTE`, `…_OCI_REMOTE` are off).
- `down`, `rm`, volumes and images have no button.

**services-give**

- 2026-12-25. **The log of a service goes to the agent with one press** (`panel/services/give.rs`): the last 300 lines, or the ones that are chosen, without keys and without the values of `.env` and of the compose file, as a file on the shelf and one sentence in the message box. What the person wrote stays above it; the same log a second time only gives the keyboard back. Nothing is sent. The button is the one solid block until something is written, then Send is.
- Pictures without Docker: `USTA_STAGE_SERVICES=well|fell|off|taken|asks` beside a driven demo puts pretended services into Preview (`stage/services.rs`).

**services-read**

- 2026-12-25. **The services of a project are read, not driven.** The new crate `ade-services` asks `docker ps` once with a form of its own (labels one by one, because the joined ones break on a comma), `docker compose config --services` for names that have no container yet, and `lsof` for a port that no container holds. `docker inspect` and `docker compose config` without a flag are never called: they print passwords. Health, the exit code and the ports come from the same `docker ps`, so there is no second call for them. A container belongs to the project when its folder is the project or one of its worktrees; a worktree whose file names its project shares the services with the main folder.
- Exit codes 130 and 143 count as stopped: somebody asked the program to end. 137 stays a failure, because it may be the memory.
- `Watch` lives as long as somebody holds it: one reading for all events within 300 ms, every 10 s when `docker events` is silent, every 5 s until Docker runs. Healthcheck events are filtered out by Docker itself.
- `Log` keeps 5,000 lines and 4 MB, tells of news ten times a second at most and counts the lines nobody saw. A fault is known by its level, its name or a status 5xx; the lines of its trace belong to it.

**sight-look**

- `USTA_MOTION=whole|reduced` tells a driven debug build how to move: the Macs of GitHub reduce motion, so a film of a motion showed one jump. `scripts/shots.sh` asks for whole motion in every script named `film-*`, and for reduced in the stills.
- A script with the line `# points` keeps the pointer where it left it.
- The scenes of the demo carry the proof of a session at rest (`BusEvent::Proof`), made from its own events as the bridge makes it.
- The panel's window over a restart is held by a test: its place, its size and the session it was left with.

**bar**

- `ade-ui/src/bar/`: `facts` reads the cockpit, `told` turns facts into cells (a pure function, a test for each cell in both languages), `fit` lets cells leave by `Turn`, `rooms` moves their widths, `face` draws, `acts` and `keys` answer, `pop` holds the three popovers.
- The bar is a view of its own and is kept (`kept::still`): it compares the words of its cells, not its facts, and redraws only when a word changed (`bar::the_bar_is_drawn_only_when_its_own_fact_changes`). At rest it asks for no frame (`bar::a_bar_at_rest_asks_for_no_frame`).
- Edits are counted once a second at most, the figures would never stand still while an agent writes.
- Services are told only while somebody watches them. The view of the services now goes on watching when its tab is left, as long as a chat of the same project is open and the bar is there; on Home it stops. Before Services were opened once in a project the bar says nothing of them: it starts no Docker by itself.
- "No connection to Claude" comes from a session that is open and offline (`Cockpit::is_offline`), it goes with the notice of that session.
- The entry for the editor is `Bar::reads(Some(Reading { server, errors, first_error, place }))`; clicks come back as `bar::Asks::{NextError, GoToLine}`. No cell is shown until somebody calls it.
- `USTA_STAGE_BAR=ahead,passed/failed/newer` puts the states on the stage of the demo for pictures, a slash waits four seconds.

**candy-changes**

- `GitView::made` holds the commits that are not there yet (`ade_git::commits_made`): read only while nothing is uncommitted, six at most.
- `panel/changes/road/` says which stops there are and where one stands (`Road::of`), out of what `next.rs` already counted. `passing.rs` remembers what was shown a moment ago, so a change moves and another session does not. `parting.rs` holds the old diff until the button says Committed, then lets its files go down into the foot.

- The foot of Changes says neither how many files changed nor the branch, and the tab has no number: the bar at the bottom of the window does (`super/bar`). Side by side went into the dots of the foot.
- The demo has a scene `road`: commit, push, open the PR and merge it, everything pretended (`stage/road.rs`). The commit of the demo comes into its tree.
- The head of the sheet of a PR and its road said Merged half a second before the button did. Now all three say it at once (`is_on_its_way_to_main`).
- Merged stood whole for 0.38 s, measured on the film. The 0.6 s now begin when the new ending is there.
- The words under the heading of the sheet of a PR dropped by 6 pt when it became Merged, because that heading is larger. It has one height now (`road::HEADING_OF_A_PR`).
- The scene `road` (`--demo road`, for the camera only) told of a lost project folder where the tree of commits stands. It tells the made-up tree now, and the merge lands in it.

**candy-chat**

- `flight.rs`: a text that goes from one window to another. `flight::begins(words, from, cx)` notes where it stands, whoever draws the same words within `OPENS` wraps them in `flight::flying`, which paints them above the dialogs.
- `session/queue/given.rs`: the first message of a chat before Claude Code has told it (`Given`). It is drawn by `prompt::prompt`, so the entry of the feed takes its place without a move (`Arrivals::stood`).
- `Hold::least_height` adds `pushes_by`: the last entry takes the room it will need along the spring, so the text above moves with it and not only once the free room is used up.
- `edge::Top` remembers which line the top edge cuts; a line that was whole a frame ago is covered over `WORDS_GO`.
- `motion::opened` and `left` end exactly at 1, there is no last step of a pixel.
- Scene `chat-sent`: a session whose Claude Code is still starting, with its first task. `next` lets it start.
- `Leaf::row` has no margin any more, `page::sheet` holds a page of the person at `leaf::LINE` 720, `page::running_head` says its name in the head once the title is scrolled away.

**candy-home**

- `home/held.rs` knows how the asked block came (`Turn`): it opens, it takes the place of the answered one from the height of its own row (`Rooms::lets_go` hands the room over), or it swaps with one the person chose. The answered one is drawn by `home/passing.rs` for the 430 ms it folds, without ids and without focus.
- `Rooms` (`sidebar/room.rs`, `sidebar/stay.rs`) can grow a line that turns into another kind (`Placed::is_another_kind`), so a row that becomes a told request does not jump.
- `home/night/` is the ladder: `mod.rs` which tasks of the queue belong to the absence, `scale.rs` the scale and the limits in it, `rung.rs` and `bars.rs` a row, `top.rs` the hours. It needs two tasks with runs, else the rows of before stand. `Morning::stretches` (`ade-core`) brings the runs of a task to the window; a host of before does not send them and gets the rows of before.
- `home/entrance.rs` lets Home enter once: when Usta opens, and with its news after an absence. 600 ms in all.
- `team/score/` is the team over the whole window (`Cockpit::team_is_whole`, the same flag that makes the terminal whole). `team/film.rs` holds the past while the line is pulled. Time and Replay of the Team tab are gone with their code, the tab is a tree.
- `R/en/black/film-1-answer` of 2026-12-26 was made with Reduce motion: the branch of that shoot had no `USTA_MOTION=whole`. It does not show how Home moved.

**forge-window**

- The strip of running checks (`panel/changes/sheet/strip.rs`): a segment fills when its check ends, stands for 500 ms when all have passed and folds. It is still when the agent works and when motion is reduced.
- `live_pr` walks the whole way of a PR in a headless window against a real repository. It is ignored and wants `USTA_LIVE_CLONE`; `.github/workflows/live.yml` of a branch `live/forge-window` builds the program for it.
- A commit and a push in one command are a push (`cockpit/forge/told.rs`).
- `Part::Links` is open in a release. Closing it again is one line in `closed::Part::is_open`.
- In a log only the line that names the failed test is red, what was expected and what came is bright, the rest is quiet (`sheet/log.rs`). The code of the program is red only when the log says nothing more.
- The head of the chat shows the sign of the row in the list when the session has a PR.

**home-still**

- Home is a view of its own (`home::Home`). A row of a session is a view too (`home/row.rs`), and everything it shows is one list, `home/shown.rs::Shown`: the row reads nothing else of the cockpit. The list is made at every draw of Home and compared with the one the row was drawn from. The same list: the row is replayed from the last frame. Another list: the row is drawn in this very frame, not in the next one.
- Fear of a row that stands still is held by `home::tests::still` and `still_session`. A table of twenty facts changes each of them (step, figures, question, name, time, order, pull request, theme, accent, tongue, size of the text, density, pointer, keyboard, width …) and asks that the row was drawn and that the window equals a full redraw, element by element and fill by fill. A field of `Shown` that no fact of the table changes fails the test, and so does a field of `TaskSession` nobody named.
- Measured in instructions of a frame (callgrind on Linux, 90 frames pass before the count, the same program twice differs by 0.2 %), v0.5.1-beta.28 to f4052e3cd, the black look. Home, 48 sessions in 12 projects: an update of one session 85.2 to 75.5 million, the same after 2,000 events a session 86.7 to 88.5, a draw where nothing changed 8.4 to 5.1. Home at rest with two sessions: 5.4 to 4.4 without an agent at work, 7.4 to 6.4 with one. The chat, 6,000 events: an event a frame 31.9 to 30.5, a scroll 31.1 to 28.2, a redraw 30.9 to 29.4.
- The words of a session's line are made once for the sidebar and Home (`signal/known.rs`): until the cockpit is told something, for a second at most, in one tongue.
- The menu of a project in the sidebar is built for the row under the pointer or the keyboard and for a screen reader; the others keep its room. Twelve projects had cost an eighth of a frame.
- The card of a hovered row reads the session when it opens, so a resting row never shows an old one.
- GPUI keeps no accessibility nodes of a view it replays, so a screen reader lost the sidebar and the chat whenever they rested. While one is there, nothing rests (`kept.rs`), held by `cached_columns::a_screen_reader_hears_the_columns_that_rest` and `still::a_screen_reader_hears_a_row_that_rests`.
- The windows of the tests bind ⌘A, ⌘C, ⌘X, ⌘V and ⌘Z in a field on Linux too (`support/fields.rs`): seven tests left the list of what needs a Mac.

**hooks-stay**

- 2026-12-26. **Hooks stay on in every session Usta starts.** `disableAllHooks: true` in the settings of a repository or of the person silently took away the cards, the guard, the mark of foreign text and the checks. Every `claude` that Usta starts is now given `disableAllHooks: false` through `--settings`, which stands above the settings of the project and of the person, also when the project has a status line of its own (`HOOKS_STAY`) and in the queue (`Kit::for_the_queue`). Only the settings of an organisation stand higher.

**host-bundle**

- 2026-12-25. **Usta.app carries `usta-host`** in `Contents/MacOS`, beside the program that starts it. It is signed first, under the name `usta-host`, with the hardened runtime and without entitlements: a signed host lets only programs of the same team and of the names `dev.usta.app` and `usta-host` speak to it. `image.sh` asks the host in the finished image for its version. Notarization goes with the app.

**host-firm**

- 2026-12-25. **The host behind its door, made firm** (`USTA_HOST`, review of the train). A host that holds the lock is found whatever the door says: two would write one history. When it does not let a window in after three tries, the history says so, with a button that ends it and starts another (`ade-host/src/link/away.rs`, `Link::starts_over`). A window at a host never changes the schema (`Store::open_at_a_host`); an earlier host nobody works at is ended and started anew, one with agents keeps them and the history says why it waits (`link/earlier.rs`).
- "Stop all and quit" believes only a host that says `Leaving`. Otherwise `usta-host stop` is sent and outlives the window (`start.rs`, `sends_who_stops_it`).
- An end no window was told of is kept (up to 1,024), and an agent that is still being opened when the person leaves the others working goes on as well.
- Nothing changes for the person: the door is closed.

**host-parent**

- 2026-12-25. **The host has a parent (piece 8a of the night queue).** `usta-host run` with a history starts `usta-host work` with the same words and waits. A host that falls is raised after 1, 5 and 15 seconds, at most three times in a row; ten minutes of life start the count anew. Its agents are gone with their terminals, the queue goes on as after any fall. A host that leaves in order is not raised, and one that never stood up ends its parent at once, so a window sees the failure immediately.
- `usta-host stop` ends a host that does not answer together with its parent, a signal to the parent is passed on. The lock, the socket and the number in `host.lock` belong to the host itself, the parent holds nothing. A host without a history (terminals only) has no parent.

**host-ports**

- 2026-12-25. **Whoever keeps the history lends the ports of the worktrees.** `ade_git::Ports` says who remembers them: without the host it is the store itself; with the host the window reads the store and asks the host to write (`StoreAsk::LendPort`, `FreePort`), and reads again to see whether the block became its own. Before this the window was a second writer of the history while the host was there.

**host-queue**

- 2026-12-25. **The queue's model (piece 1 of the Night).** Nothing calls it yet. `ade_core::queue` has the task, its eleven steps, the reasons, the requests of a window (`QueueAsk`), the rules (two at once, a reserve of 20 %) and what was seen of the plan. `QueuedTask::meets(news)` is the whole table of moves without any I/O: it answers with the changed task, what has to be sent to the agent (`task`, `mend`, `reset`) and whether everybody pauses, or refuses.
- Every send has a key (`task:<id>`, `mend:<id>`, `reset:<id>:<stop>`). A test throws 3,000 random nights at a task: no key comes twice, there is at most one continuation after a failure, an end is an end. The store never takes a send back from `heard`.
- One migration makes the tables of the queue: `queue_tasks`, `queue_runs`, `queue_sends`, `queue_state`, `plan_seen`. The ports of the worktrees (piece 5) come with a migration of their own. A step, its run and its send are written in one transaction, before anything is done outside. The recorder does not write queue events, only the host does, through `Store::keep_queued`.
- Decided here, the contract is silent: signing in again in the middle of a turn is a question to the person (`asked`, `sign_in`) and pauses the queue; no payment ends the task and pauses the queue; seven stops (limit or reserve) end the task as `limit_again`; a deleted session takes its finished task along, a removed project all of its tasks; "put again" keeps the old id in `again_of`.
- The migration is number 13, after the two of `super/sight-data`.

**ideas-schedule**

- **Schedules live in the host** (`ade-core/src/queue/routine.rs` the rule without any I/O, `ade-host/src/queue/routines.rs` its keeper). `Routine::since` is the moment up to which everything is dealt with; what is due is counted from it in the zone of the Mac, nothing else is kept. The rule and the tasks it called are written in one transaction, so a fall in between neither loses a run nor doubles it. A test sleeps through a year at random for all nine choices of days: every hour is either run or told, never both.
- A run that is up to an hour late begins (the lid was opened at 09:20), later it is told as missed. Whether the Mac slept or Usta was closed is not known, so the words name both.
- `QueuedTask::call` names the schedule and the hour a task came from. Missed hours of one schedule are one line until somebody sees it.
- A finished run marks the older, unseen runs of its schedule as seen, but only those that were skipped or changed no file and asked nothing: one finding in the morning, the freshest. Runs with changes stay.
- A schedule is kept for long, so it holds no key: the host refuses a text with a known key or with a value of the project's private files.
- While a schedule is on, the host stays after Usta is quit, also when nobody works, and nothing is asked about it; idle agents end as they did. The Mac is kept awake for its hour as for a task with an hour: on the mains, from six hours before. After a restart of the Mac nobody starts the host before the window is opened.
- Claude Code has `/loop` and `CronCreate`: they live in one session and only while it is open. Claude Desktop has schedules, without the queue, the reserve and the checks.
- N-13: `docs/VISION.md` names the schedule, `ways.rs` holds the words and that a schedule says nothing once it is off.
- Migration: `queue_routines`, two columns in `queue_tasks`.
- The door is `closed::Part::Schedule`.

**knows-clashes**

- `knowledge::clashes` finds nine kinds of quarrels between the rules of a project without a model. Only what loads together is compared. The rules that guess are tried on twenty public repositories, listed with their commits in `crates/ade-project/tests/corpus/files.txt`: push a branch `corpus/<name>` and GitHub fetches them (`scripts/corpus.sh`) and prints every finding. A finding nobody has judged in `judged.txt` fails the run, and so does a rule that is wrong once in five.
- Words that keep a rule quiet stand at the top of its file under `clash/`. A new false finding is answered there, not by a softer message.
- `ade-project` is built with `opt-level = 2` in the dev profile, like `ade-draw`: a hundred files of rules are compared in 26 ms on Linux instead of 240.

**knows-decisions**

- A decision is a file in `.ade/decisions` of the project (`ade_project::decide`), with the session and the event it came from. A bookmark beside an answer of the agent and the command "Save as a decision…" open the form; the palette finds decisions by their words, Knowledge lists them and leads to the place in the chat.
- A decision made in a worktree is saved there and comes with the merge. `Cockpit::look_at_decisions` reads the project and the folders of its sessions.

**knows-ollama**

- `ade-small` calls a model of Ollama on this Mac for three small jobs: the title of a new session, the draft of a commit, the summary of a finished turn. Off by default, and while it is off no connection is made. Only a loopback address is ever called, no redirect is followed, a model that goes to a cloud is not offered.
- A title of the local model gives way to the person and to Claude. A draft is the placeholder of the message field, so typed words always win. A summary says "local model" and is never evidence.
- One job at a time, three wait, the oldest gives way. No answer in time, a refusal or nonsense leaves everything as it was.
- The demo has an invented project on the disk (`demo_ground.rs`, one folder `usta-demo` in the temporary folder), read by the same code as a real one. Pictures: `scripts/shots/knowledge*.txt`.

**knows-screen**

- The tab "Agents and skills" of a project is "Knowledge": what a session begins with and its weight, rules that quarrel, the memory of Claude Code, skills, agents, servers and hooks. It has no door any more, the old tab is gone.
- `Looked` (`cockpit/knowledge.rs`) is read in the background when the tab opens, when the setup of the project changes, after a session with a conversation begins and after every save. The view draws `knowledge::lines`, a plain list that tests read without a window.
- The home of the person comes from `Launch::person`. With `--data <file>` it is the folder `person` beside that file, in a demo there is none, so no run of an agent reads the real `~/.claude`.
- A file is saved through `ade-files`: a change from outside is never written over without a yes. A note of the memory goes to the Trash (`trash.rs`), first its line in `MEMORY.md`, then the file.

**knows-sources**

- `ade_project::knowledge` says what a session of a project begins with: rules, imports, memory index, skills, agents, servers, hooks and what Usta adds, each with its owner, its weight in tokens and why it is not loaded. It reads files only; the list of files of the project comes from outside (`tree`).
- A weight is `Cyrillic / 2.2 + the rest / 2.8`, an estimate. The whole comes from the first answer in the transcript (`ade_bridge::first_request`).
- The hook `InstructionsLoaded` is heard now. The bridge keeps what it names in `<data>/loaded/<session>.jsonl` (100 sessions at most), wakes no session with it and writes no row.

**lanes-parent**

- Up to 48 lanes a line has a lane of its own. All lines over that had lane 48 together, so a line that ended there ended every other one that passed: in the history of Usta itself (51 lines at once) the merge `54806a32` led to `22af2ed5` instead of `99c81252`. Now each line of the crowd has a number of its own above 48 for its ends. Between them the crowd is still told by one line in lane 48, so a row never costs more than 49 passing lines however many branches there are.
- The window looks as it did: the sidebar is 360 px at most, there it draws everything from about the seventeenth lane on as one thick line, and `History::width()` stays 49 at most. What was wrong was the answer of `ade-git`.
- Held by `a_line_without_a_lane_of_its_own_ends_at_its_own_commit` and by twelve random histories of 400 commits and up to 90 branches, compared with git (`histories_with_more_lines_than_lanes_are_what_git_tells`). The first 400 commits of a long wide history are held too (`the_first_part_of_a_wide_history_ends_its_lines_where_git_does`).
- As fast as before, both ways in one run on Linux, the middle of 21 (debug build): 189 and 183 ms for 50,000 commits in 14 lanes, 329 and 327 ms for 20,000 commits of 90 branches, 299 and 301 ms for 20,000 commits of 3,000 branches.

**links-firm**

- Every order of compose that Usta types runs with the remote includes switched off (`docker::told_to_stay_near`), Stop, Restart and Shell too.
- `gh pr view` and `glab mr view` without `--json` bring text of others; `--author @me` frees a command only while it asks for no comments and no reviews. The names in `gh pr list` and `gh issue list` still bring no mark.
- What was said on the bus before the typing goes to the host before the typing (`Holder::says_in_turn`), so a mark is not late after a lost connection.
- `git checkout` with one word leaves the branch even when the word has a dot; `git checkout a.rs && git push -f` asks now, `git checkout -- a.rs` does not.
- `no-new-privileges` is a protection and not a danger; the rights and the network of a build are named; an old Compose that does not tell the env files is said to be unchecked.
- `dotenvx`, `mise` and `railway run` are read through; a migration by the name of an MCP tool asks; Docker on `tcp://localhost` and Rancher Desktop are this Mac.
- Text of others is a change of the session (`SessionChange::Reads`) and not only a word to the bridge, so a session from long ago keeps its mark until its agent starts. The log of a check marks the session when the PR comes from a fork.
- A panel that is held by one session starts logs and opens servers for that session, not for the open chat.
- The window of the panel follows its services when it opens. A list of logs that could not be read is not written over; the panel says why.

**night-awake**

- 2026-12-25. **The host keeps the Mac awake** (`ade-host/src/awake.rs`, `awake/door.rs`). An IOKit assertion `PreventUserIdleSystemSleep` named "Usta: agents at work": the screen goes dark as usual, and macOS forgets it with the process, however it ends.
  - It stands while a session works and for 60 s after the last one. It is made for 15 minutes and anew every 5, so a host that hangs does not hold the Mac for ever.
  - The power is asked once a minute. Under 20 % without a cable the Mac may sleep, from 25 % or with a cable it is kept again.
  - `Awake::stands` tells the queue what the power is and whether it is low; `Need::OnlyWhenPlugged` is for a queue that waits for a limit. Nothing asks for either yet.
- The window says it in two places: the question at leaving, when an agent is in the middle of a turn, and the hint at Working on Home. A command an agent left running keeps nothing awake, so nothing is promised about it.
- The functions of IOKit are declared by hand beside `core-foundation`, which the host has already: six of them, and no new crate.

**night-back**

- 2026-12-25. **Go back to here** (`cockpit/back.rs`, `session/back/`). The points were kept before each message since long, now the window knows them.
  - The hour beside a message turns into the sign of the return under the pointer. Without a point its hint says why: no git, or no longer kept. In the palette "go back" lists the messages of the chat that have a point.
  - A message and its point belong together by their time, 15 s apart at most. Nothing about it is written into the store.
  - The window lists what comes back, goes away and returns, what the person changed, and what stays with the reason, each file with its lines. Under it stands what never comes back, and what the agent did since then that is of this kind: commits, pushes, packages, containers, a database, a server.
  - "Go back, keep mine" leaves the files of the person. "Go back with mine too" keeps their text in the point before the return, and Undo brings it back.
  - The files are compared once more at the press. When they changed meanwhile, the new list stands in the window and nothing goes back. The bridge looks a last time before it writes.
  - After the return a line over the message field says so until the next message, with Undo. Undo leaves alone what was written after the return. Files that did not come back are named with the reason and can be tried again.
  - The feed keeps a row "Went back to 14:41". Pressed, it leads to the files as they were before that return, as long as the point is kept.
  - A message with a point is a stop of the feed: the arrows come to it and show its sign, Tab goes to the sign, Enter opens the window.

**night-list**

- 2026-12-25. **The queue of the night has a screen** (behind `USTA_HOST`, `closed::Part::Host`). What the window knows of it is `Cockpit::state().queue()`, what it wants goes through `Cockpit::tells_the_queue`.
  - `ade-ui/src/queue/`: the words of every step and reason (`words.rs`), the one line under the title, the most important first (`head.rs`), with the bar of the plan and the button that belongs to it.
  - Home has a section Queue between Working and Ready (`home/queue.rs`): tasks that wait, are being prepared or wait for a limit. A task whose agent works is told once, as its session. Eight at once, the rest behind "more".
  - A task is moved with ⌥↑ and ⌥↓, taken out with ⌫ (ten seconds to take it back), changed with Enter.
  - `new_task/`: the form. Enter adds the task, empties the field and keeps the choices, so five tasks need no mouse. ⌘⇧N, "Add a task" on Home, the palette and the menu Session open it.

**night-open**

- 2026-12-25. **The door of the night is open.** `closed::Part::Host` is gone. `USTA_HOST=0` closes it again for one run: agents live in the window as before. To close it for everybody, revert this one commit.
- An agent that fell in the middle of a turn never went on: its session still looked at work, so nothing was typed. Now the host says that the turn is over before it starts the agent again (`Drive::comes_to_rest`), and the engine believes a rest that is newer than its own (`engine/learn.rs`). Claude Code sends no `Stop` after a hook answered `continue: false`: seen live, 2.1.358, twice.
- The words of the pause decide whether the work goes on. With "Do nothing more now" the agent ended its turn after `continue` without doing anything; now the words say that the next message ends the pause (`queue/line.rs`). One live run each, Haiku, the hook was a stand-in.
- An agent that ended while its text was being typed was started twice or not at all. The end now waits for the answer of the delivery (`Live::ended`), and the delivery does not wait for an agent that is gone.
- A host that leaves lets its queue rest before it ends the agents: their end is no fall of theirs. A task that was begun goes on with its conversation and never begins anew (`Rise::GoesOn`).
- A text with a key is heard although its echo hides the key, and a finished task forgets the key.
- A project without a commit is worked on in its own folder: there is nothing to make a worktree from.
- The price of a task is the sum of its runs; Claude Code counts from zero after `--resume`, seen live.
- `git add -f .env` and a commit in another folder of the same command are asked about (`secret_guard.rs`).
- The night after two reviews (`ade-host/tests/all/pauses.rs`): the pretended agent now sends `StopFailure` as Claude Code does, and the clock of a test goes ahead (`time::goes_ahead_for_all`) instead of being waited for. A session is brought to rest before `continue`; silence counts from the moment the work went on; a network and a server cost the one continuation, not the task; a task is not over while its command runs, for 30 minutes at most.
- "Stop all" pauses the queue (`QueueDo::WaitForThePerson`), a restart does not. Who was at work is put aside (`QueueNews::IsPutAside`), and that is no fall.
- What Usta may type by itself is a type, `OwnWords`: a task, `continue`, a message the person put ahead. `ways.rs` holds the list.
- A resumed conversation counts its price from nothing, so `spending.rs` is told when a run began (`TaskSession::counts_from`).
- Whether Claude Code honours a hook timeout of twelve hours was not seen live. If it does not, the menu stays in the terminal without an end.
- Trust follows the git root, and only a person gives it. `cockpit/unopened.rs` reads it in the background (`ade_bridge::greeting`) when the form opens, a task comes, the window is back or an agent stops greeting. The text of the form waits in `Unopened::draft` while Claude is opened.
- `tests/all/live_night.rs` sleeps: it runs the real Claude Code over a folder a person trusts (`USTA_LIVE_GROUND`, `USTA_LIVE_HOST`) and stops at the question of trust.

**night-secrets**

- 2026-12-25. **`.env` stays out of commits, notices and reports.**
  - A commit from the window with nothing staged takes every file it shows except the private ones, and names them: "The 1 file you see. .env looks private and stays out". A file staged by hand goes in and is named too. The removal of a private file hides nothing and goes along.
  - `secret_guard.rs`: before an agent runs `git add` or `git commit`, the bridge looks whether a private file would go in, and answers the hook with `ask`. Claude Code then asks the person. A file git ignores is nobody's concern.
  - The report somebody copies about a git fault no longer holds the values of the project's private files, whatever they look like. They are read at the moment of the copy and kept nowhere.
  - Tests with a mark in `.env`: the store and its `-wal`, the search, the notices, the copied report, the points (not in the objects of the project, not in a mirror push), a worktree with a loose `.env` is not taken again.

**queue-awake**

- 2026-12-25. **The queue knows a low battery and says when it needs the Mac awake.** With a low battery nothing new begins and nothing goes on after a limit, the reason is `Battery`; who works is left alone. `need_of` (`ade-host/src/queue/need.rs`): a task that is prepared, started, worked on or checked needs the Mac awake; a reset or a set hour within 6 hours needs it only on the mains; a question, a pause and a far reset do not.
- Decided: a task "at 02:00" is waited for like a reset, though the contract names only the reset. Without it an idle Mac would sleep past the hour. To take it back: the `TaskAfter::Time` line in `begins_at`.
- `who_needs_more` joins what the queue needs with the agents at work, one `awake.rs` keeps the Mac for both and tells the queue about the battery. After a sleep past the hour the task begins on waking, within the 4 hours of the contract.
- A Mac with less than 20% and no mains begins no task, so the tests of the queue need the mains too.

**queue-ground**

- 2026-12-25. **Ground for the queue in the host.** Every write into a terminal says why (`ade_terminal::Why`): the person, an answer of the terminal itself, or one of the five words Usta may begin a turn with; these five are noted down with their size, never with their text. Reading the screen of Claude Code (`reading.rs`) moved from the window to `ade-terminal`, so the host sees a menu as well. The bridge can be given the checks of one task (`OwnChecks`) and asked whether a message stands in the transcript (`was_told`). What a tab was started from (`About`) is described in `ade-host`, for both sides.
- Nothing of it is seen in the window.

**queue-limits**

- 2026-12-25. **The queue keeps the reserve and stops what goes nowhere (piece 10).** `Halts` of the bridge says "stop" to one agent at its next tool (`continue: false` with a refusal), the turn counts as over when it rests or after 3 s of silence. The driver uses it when a window of the plan comes to the reserve, and when an agent goes round in circles for the second time (the same command failing six times, or a change made and taken back). 30 minutes without a sign and without a tool at work stop a task as well.
- After a reset one task goes first, the others after its first number: a number from before the reset is no number any more. A limit that comes again is not tried sooner than after 15 minutes.
- Agents of the queue are started with `autoContinueAtUsageLimit: false`, so only Usta goes on after a limit; before "continue" the menu of the limit is closed with Esc, only if a menu is shown.
- Not checked with a real `claude`: whether `Stop` comes after `continue: false`, and what the menu of a real limit looks like.

**queue-morning**

- 2026-12-25. **The morning of a task (piece 13).** When a task is over the host puts together what happened without a model: `Morning` in `ade-core/src/queue/morning.rs` holds the outcome, the joined proof (`Proof::joined`: the last word of every check, a later change ages it), what needs a look (no checks chosen, checks that did not run, a private file, a question at the end, a fall, a shared folder) and the cost (time and dollars of its runs, the plan before and after). "Proven" needs a check that passed and still holds. It is kept in `queue_tasks.morning` and told as `QueueMorning`; a proof that comes later makes it anew, a host that rises catches up.
- Not here: the diff of the task's branch against its base, the screen.

**queue-said**

- 2026-12-25. **Messages that wait in a chat go out without a window (piece 9).** While a window is open it sends them itself, as before. When the last one is gone the host takes over: every 2 s it looks at the messages kept in `unsent`, and types the next one when the agent of that chat rests, shows no menu, has no trouble and is not at a task of the queue. A message is marked as on its way in the same row before a key is pressed, so a window that comes back does not send it again; after a fall of the host the transcript says whether it arrived.
- What the person held back with Stop stays held after a restart too (`Unsent::is_held`).
- A message Claude Code did not take is put into the chat with its text, the ones after it wait for the person.
- Decided: the sender changes with the presence of a window, the queue itself did not move into the driver. One sender at a time either way, and the screen stays as it is. To take it back: remove `says_what_waits` from the driver's round.
- Three tests hold what Usta may say to an agent (N-13), in `ade-host/tests/all/ways.rs`: every place of the host that writes into a terminal is counted by its reason; a stand-in that keeps every byte hears the texts of the tasks, one "continue" after a fall and one after a limit, a message of the chat, and nothing else; with an empty queue, a limit that is over and a fault of the server not a byte comes. The last one watches for 10 s, it has no clock of its own to turn.

**window-linux**

- A working branch `super/**` no longer waits for a Mac to test its window. `check.yml` builds the window and its tests once on Linux (`window-linux-built`), five machines run a share each (`window-linux-1` … `-5`), one checks the list of what only a Mac can tell (`window-linux-list`), and `window-linux` says the verdict of all. Release branches, `beta` and tags run everything on Macs as before; `scripts/green.sh` still asks for `lint`, `crates` and `window` of a Mac.
- 1,800 of the 1,830 tests of the window run there, from the push to the verdict in 6 minutes 3 seconds when the cache is there, in about 12 without it. The other 30 stand by name in `scripts/window-only-on-the-mac.txt`: what signs and wraps a release, pictures on the clipboard, fonts of macOS, ⌘ in a field and as it is written, parts of the terminal behind the host, quick copies of folders on APFS. A name there that is no test, or a test there that passes without a Mac, fails the list.
- What Linux never sees: `--smoke`, which opens a real window, Metal, the menu of macOS, code under `target_os = "macos"`. A change to those is proven by the release branch.
- The first whole run found a test that was red on the release branch itself: the walks without a mouse covered 24 scenes of 31.
- The cache of the build is written by `beta`, or by the first branch that finds none, without the crates of the workspace.
- The walks without a mouse are eight instead of four, and a share begins with its long tests: they stood at the end of the alphabet and everybody waited for them.

**papers**

- 0.7.0 has three films in What is new (`news/clips/{night,merged,bar}.json`), 3.4 s each: the queue goes on while the window is closed, a pull request walks the road to Merged, a figure changes in the bar and its cell opens. They are drawn after the real screens: the inks, the order of the bars and the place of the ring are those of `home/night` and `panel/changes/road`.
- A film has a sixth ink, `agent`, for what an agent does and for the one main button.
- The lines of 0.7.0 in About and in the headline of the release are the first things of the changelog. The door of a part decides whether it is told: Code and the schedule are not mentioned.
- "What leaves your Mac" in the README names the questions to GitHub and GitLab since `Part::Links` is open.

### 0.8.0: the code inside, a line that knows its reason, sessions that will collide (2026-12-26)

- `Around::holds_its_work`: the copy has uncommitted files and they are of this session, by its own worktree or by its own edits. A folder shared with others is not guessed.
- `Pr::tells_checks` decides who speaks in the bar. A local failure stays when the PR has not failed: a fall is never hidden.
- `Rung::can_be_folded`, `Columns::is_low`: below 720 pt of height.
- 2026-12-26. `Cockpit::has_an_empty_panel` (`cockpit/frame.rs`) folds the panel up to 1000 points while git is read or is clean. A pull request, commits that wait, a rebase under way or a conflict keep it open. What the program itself opens (a terminal lent to a question, the first work of a fresh install) does not count as the person's choice; the choice lives until Usta is closed.
- When Usta does not know which files the person changed, the window of a return says so in sight; the other remarks are a hint of its first line.
- After a return the word that undoes it stands once, above the field; the row in the feed has it when that line is gone. The word above undoes at once, the row asks first.
- The words of a message are not searched among the commands of the palette, only `Go back to 09:45` and its synonyms.
- The button that keeps a decision was built for every answer of the chat and seen only under the pointer. It is built for the answer the pointer is on, for an answer already kept and for a screen reader (`session/items.rs`), held by `decided::the_mark_of_a_decision_takes_no_room_in_the_chat`.
- The words under the heading of the sheet of a PR dropped by 6 pt when it became Merged, because that heading is larger. It has one height now (`road::HEADING_OF_A_PR`).
- The scene `road` (`--demo road`, for the camera only) told of a lost project folder where the tree of commits stands. It tells the made-up tree now, and the merge lands in it.
- "0 commits made" came from the base branch without a pair on the server: nobody knows how much of it is new. Unless the session committed something, there is no road and Push is quiet (`Foot::when_nothing_was_done`).
- The digits of a figure that stand moved by a part of a point when the others began and ended their turn: the turn was drawn from the rounded right edge. It is drawn from the left one now.
- The verdict of a goal is a line of the transcript: `type: attachment`, `attachment.type: goal_status`, `met: true`. The evaluator is a Stop hook itself (code.claude.com/docs/en/goal), so its line may come after Usta heard the Stop: the engine reads on for a minute (`engine/goal.rs`, 0.7 s, then ever later), only while a goal is set or when it is not known whether one is.
- How a goal that ended at its own limit is marked was not seen in a live transcript. Claude Code 2.1.358 knows the difference ("Goal ended by its own stop rule"), so any field Usta does not know, other than null or false, and any older version keep it silent.
- What an earlier talk brought along is older than the session and is not told again.
- The card of an active goal goes with its verdict, whatever the verdict was. An impossible goal still leaves its card until the next `/goal clear`, `/clear` or the end of the agent: its line was not seen either.
**editor-again**

- 2026-12-25. The editor remembers. `desk.json` beside the drafts holds the open tabs and which one is in front; after a restart they stand there, and no file is read before its tab is looked at. It also says whether Usta ended well: after a fall an unsaved text says «Restored after a crash», otherwise «Not saved yet».
- A file that Usta was writing in place when it fell is offered whole again: a message on the screen, its tab in front, «Put the earlier text back · Leave it» (`AtStart::torn` was only counted before).

**editor-care**

- 2026-12-25. Nobody's work is lost by the tree or by a save (review of the tree, C-04, C-05). Taking back a new file asks when something is written in it, and the Trash is always told. A draft goes with its file and its folder (`Drafts::go_along`), and no file may take the name of an unsaved text. A save writes or refuses, it never joins by itself: what changed on the disk is met on the screen, told, and only then written (`Disk::write`, `Document::tells_whether_it_was_saved`).
- In a file above 256 KB what came is met again once the hand rests, instead of being joined in the main thread; a file above 2 MB can no longer be written into itself.
- Unsaved texts of closed tabs come back as tabs after a restart; closing such a tab says that its text is kept.
- 2026-12-26. The tree used to stand one file behind: the page told what is in front while it was being drawn, and GPUI calls nobody then. It is told after the drawing now.

**editor-chat**

- 2026-12-26. There are two views of the chat, the second one waits behind. It answered ⌘L as well and took the keyboard into a field nobody sees. Only the one in front answers now.
- 2026-12-25. ⌘L in the code gives the chosen lines to the message as a file with its lines, `@"lib/total.dart#L28-30"` (`ade_core::enclosed::with_lines`, `parted`). Nothing chosen: it only leads to the field, as before. Of a private file only the path is given. The tile leads back to the lines.
- The tree gives a file or a folder by its menu.

**editor-clash**

- 2026-12-25. The dispute with an agent about the same lines is settled in the text itself (C-05). `editor::settle` is the pure part: the places, a choice, what stays open. `document::contest` keeps the dispute: places go with every letter, 120 ms after the last one the three versions are met again, a choice that changed the text can be taken back with ⌘Z and the dispute stands as it was. ⌘S does not write while a place is open.
- The version of the other side stands on blank rows of the kit (`Spacer`) under the lines of the person: `editor::beside` lays the block over them in the same frame, from the fresh bounds of the row, so it neither lags behind a scroll nor covers a letter. The rows do not move the line of the cursor (`document::rooms`). Someone who types gets the block after 400 ms of quiet.
- `Basis::meets` says what the agent wrote over: when a line is as it was before the save, the page shows the lost lines at once and offers them back; when he wrote it anew, one quiet line with «Show» says so.
- What was not taken is put aside for 7 days (`Basis::puts_aside`).

**editor-desk**

- 2026-12-25. The third piece of the editor, still without a window: the tabs (`editor::desk`) and the one line above the text that says why something is not as usual (`editor::reasons`), with its words in `words/code.toml`. The order of the reasons and the words are those of the design.
- `ade-ui` depends on `ade-files` from here on.

**editor-diff**

- 2026-12-25. A line of the diff is changed where it is read (`panel/changes/one_line`): «Change the line» beside the note, or E on a line. It is written only if the line is still the one that was seen; an open file is changed in its tab. A toast undoes it.

**editor-doors**

- 2026-12-25. Two ways into the editor, while its door is open: «Edit here» comes first in the menu of a changed file, and a file in a drawing that is not among the changes opens in Usta instead of another program. With the door open the menu of a changed file is called «More», for it holds more than staging then; in a release it keeps its name.

**editor-file**

- 2026-12-25. The fourth piece of the editor, still without a page: an open file. `editor::disk` reads and writes in the background, `editor::document` holds the field, what the file was when it was read, and why it is not as usual.
- Saving joins what the agent changed elsewhere in the file and writes both; where the same lines changed, nothing is written and the text of the person stays as it is. Letters typed while a save is under way stay unsaved. What the save brought comes into the field as one step of undo, and the cursor stays at its word.
- An unsaved text is kept half a second after the last letter and comes back at the next opening. A private file is never kept.
- Not here yet: the choice between two versions of the same lines, the watch over a file that is open, what is left after a crash. `Basis::meets` already says what the agent wrote over; nothing shows it yet.

**editor-finder**

- 2026-12-25. ⌘K and ⌘P find files, lines and words of the project (C-02), behind the door of the code. `ade_files::search` looks for words in the text with the engine of ripgrep, over what is open and not saved; private files are never read. `command_palette::arranged` is pure: one best row, then the groups in an order that never changes. `finder` ranks the files in the background, `in_text` brings the lines as they come, at most 200.
- Enter pressed before the answer waits for it and goes to the first row.
- `Document::goes_to_a_spot` opens a file at a line, a column or a word. The tabs remember the last 50 files.
- Without a project at hand, and in a release, the palette stands as before.
- To measure: `cargo test -p ade-ui --release --test perf -- --ignored --nocapture fifty_thousand_files`, the line `palette_letters`.

**editor-firm**

- 2026-12-26. Both reviews of the editor are answered in one branch. Notes of what a person saved stand beside the points in the git folder as `by-hand`, one line a file, and are thrown away with the points.
- `RootWatch` of `ade-files` is the only watch over a whole folder; everything else follows single files.
- A release is built with the feature `code`; `image.sh` refuses an image without the grammars.
- `licences.rs` in `ade-files` names the terms a crate may have. A new one is added there by hand, with a reason.
- A language server hears whether its edits landed only after the window decided. `checkOnSave` of rust-analyzer is off, Usta asks for `runFlycheck` itself.
- `rest <ms>` in a driven script waits by the real clock, for servers and agents that are real.

**editor-folds**

- ⌘W closes the file when the keyboard stands on its tab. It used to close the window.
- 2026-12-25. A line inside a fold is opened when anything goes to it: a mistake, a found place, a link, a line of the palette (`document/folds`). Before that the cursor stood where nobody saw it.
- The pair of brackets (`document/pair`) skips words and remarks line by line, looks no further than 1 000 rows. A bracket inside a remark or words of many lines may be paired.
- C, Java, Ruby, shell and SQL have no grammar here; they fold by their indents (`editor/indents`), up to 20 000 lines.

**editor-follow**

- 2026-12-25. ⌥⌘F goes after the agent of the chosen session (`editor::follow`): its files open in one tab for a look, the place of the edit is in the middle and glows. Not more than one jump in 1.5 s; two helpers at once, it stays with the first until the file is done. A key, a click or the wheel over the code lets go, ⌘ does not. The end of the turn is told for 10 s and leads to Changes.
- ⌃- and ⌃⇧- walk back and ahead (`editor::trail`); following leaves no trail.
- ⌥⌘F used to open the replacement of ⌘F, behind the same closed door; that one is now the arrow of the bar and a command.

**editor-forms**

- 2026-12-25. «Format this language on save» is a command of the palette and off until it is chosen; the choice is kept by language in `desk.json`. ⌘S waits for the server one second at most, then saves the text as it is and says so. Closing and quitting never wait for it.

**editor-hunt**

- 2026-12-25. The project is searched and replaced in a tab of the code (`editor::hunt`): `model` holds the rows and is pure, `stream` is shared with `%` of the palette, `swap` makes the edits. A line is replaced only if it is still what was shown.

**editor-leave**

- 2026-12-25. The editor loses no letter when Usta goes. Quitting waits (3 s at most) until every open text is in its draft or saved. A text that nothing keeps, that of a private file or one the disk would not take, is asked about: «Save · Don't save · Cancel» when nothing else is at stake, one sentence more in the usual question otherwise. The Mac hears of it before it logs out, an update waits for it («After you save»).
- A tab lets its document go only when the draft is on the disk. A draft that could not be written brings the tab back with the question. The same tab opened again meanwhile has its document with it, undo included.
- «Save» in the question of a closing tab waits for this very save (`Document::saves`). When it is refused the tab stays, says why and hears again; before, a later ⌘S closed it.
- A link that leads to a private file is private too.

**editor-lines**

- 2026-12-25. Without a server the editor moves, doubles, removes and comments lines, chooses the next or every same word (`editor::{lines,remark,same}`, pure), finds and replaces in the open file (`editor::find`, the same engine as the project search, so letters of any alphabet are met in any case), and marks what changed since the last commit (`ade_git::{committed_text,line_changes}`, `editor::gutter`). A click on a mark shows what was there and puts it back.
- Commands that need an open file are in the palette only while there is one.

**editor-links**

- 2026-12-25. A path in an answer (`` `lib/total.dart:12` `` or a link to a file) is a link when the file is there (`session/paths`), and opens in the code at its line. The files are looked for in the background and in one place for the whole feed; a message is turned into links only after it was poured out, and one with a drawing is left as it is.
- Not done: the terminal and the output of commands.

**editor-live**

- 2026-12-25. An open file follows what happens to it on the disk (C-05, the first half on the screen). `Disk` watches every open file (`ade_files::Watch`), a return to the window looks once more, and `Document::looks` meets what it finds: an edit elsewhere is joined at once, one step of undo; the same lines are left as the person has them (the choice comes next); a file that is gone says so and forgets it when it is back. A look that was overtaken by a save or by another basis is thrown away and taken again.
- Who wrote is known from the edits the agent reports (`Cockpit::hand_in`): the name stands in the line when the report is at most 5 s from the change. Another program has no name there.
- An edit of the disk moves neither the line of the cursor nor, when the cursor is out of view, the first line in view (`document::bringing`).

**editor-merge**

- 2026-12-26. `ade_git::merge_here` leaves a merge open in the folder of the session, with the base in the marks (`diff3`). The editor reads mine, theirs and the base out of the marks and shows them as a dispute; the marks stay in the file until the last place is settled, so nobody commits a half by accident.
- An open tab comes to a conflict in two steps (`Parting::road`). First it takes in what git joined by itself, with my side as the text it meets; a line typed at such a place is asked about. Then it stands on the common ancestor, and the places of the conflict are asked about. Only a choice of the person writes the file.
- A conflict without the base in its marks (plain `git merge`), or with the base equal to one side, has a base that nobody wrote, so the place is always asked about, also when one side deleted the lines.
- `ade_git::is_parted` waits up to two seconds while `index.lock` stands: git writes the files first and its list after them.
- The merge a file belongs to is found by the file, not by the session in front.
- What is settled is told to git with `git add` as the file is saved. How many files are settled is read from git (`--resolve-undo`), so it survives a restart.
- `editor::facts::facts` tells the bar below where the cursor stands and how the language server does. The bar listens to the page of code and to the field in front (`bar/reading.rs`); a press on a cell is F8 or ⌃G.

**editor-offers**

- 2026-12-25. Words are offered while one types (`editor::tongue::offering`): asked for 100 ms after a letter, `.` or `::`, narrowed down by Usta until the server says its list was cut. Enter and Tab take one, ⌃Space asks, Escape shuts. Nothing is offered in a comment or in a string.
- A snippet is read by `tongue::snippet`; Tab and ⇧Tab walk its places. What an offer brings along (an import) comes after the word, so a slow server does not hold the hand.

**editor-output**

- 2026-12-26. `code::output_block` underlines the place in a line of a command or of a check, `session/paths::lead` asks the same memory as the links of an answer whether the file is there. The first file of a line leads. A diff and the output of other tools stay as they were.

**editor-outside**

- 2026-12-25. «Open in…» in the tree lists the programs found on this Mac (`outside`, by bundle id through `NSWorkspace`), the last chosen first, and «Default app» below. A file that stands open goes with its line and column. JetBrains programs are asked through `open -na … --args`, so Usta never holds or ends them. Nothing goes through a shell.
- Not tried with real programs. The tool of Xcode was seen in its place on a Mac; the places of the others are from memory, and a program without its tool in place is not offered.

**editor-page**

- 2026-12-25. The fifth piece of the editor: the page «Code», behind the door `closed::Part::Code`, so nobody with a release sees it. ⌘E goes to the code and back to where the person was; ⌘S saves, ⌘W closes the tab and only without one the page, ⌘⇧] and ⌘⇧[ walk the tabs. Outside the code these keys mean what they meant.
- A key without a context counts as if it were bound at the deepest place, so a key of the window wins over one of a page around it. A page that wants ⌘W for itself has to name the place where the keyboard is (`CodePage || (CodePage > Input)`) and to be bound after the window; `>` is weaker than `||`, hence the brackets.
- In this step the code stands in the place of the chat (variant «В» of the paper). The chat beside it comes with its own piece.
- What a fallen Usta left in the files is looked after once at the start, in the background; no file is read before that is done (`Disk::begin`).
- Not here yet: a picture is told as «not text», «Open in…» opens the usual program at once instead of a menu, the way from Changes and from a drawing.

**editor-pictures**

- 2026-12-25. A changed picture is shown before and after in the changes (`panel/changes/pictures`), with its size in points and in bytes; up to 20 MB, up to 24 pictures at once, read in the background. A picture that cannot be read is told as a binary file, as before.
- Not done: one above the other and a slider, the checks behind a clear picture.

**editor-place**

- 2026-12-25. The chat stands beside the code: opened from a chat, the code takes the middle and the chat becomes the first tab of the panel (`PanelTab::Chat`, only in `CenterView::Code`). The panel opens for it when there is room and is as it was after the code is left. Without room the code has the middle alone and ⌘L leads to the chat.
- `Cockpit::shown_session` names the chat beside the code too, so what is read there counts as read.
- The move itself has no motion yet.

**editor-remedies**

- 2026-12-25. ⌘. in the code opens what the server can do here, fixes first; without anything it says «Nothing to fix here». What is chosen is one change over all its files with one undo (`CodePage::sweeps`). A server may ask to change files only for a few seconds after a command of its own was chosen; at any other time it is refused.
- Outside of the code ⌘. still stops the project.

**editor-renames**

- 2026-12-25. `ade_files::write_all` changes many files as one: every stamp is looked at first, a file that changed meanwhile is left and named, a full disk puts everything back, `put_back` undoes it without touching later work. `CodePage::sweeps` is the same for the open tabs: a tab with unsaved text is changed and not written.
- F2 renames a symbol where it stands; when it stands in more than one file, the files and their counts are shown first and nothing is written until the second Enter. The line above the text undoes all of it.
- «Format the file» is a command of the palette without a key.

**editor-rest**

- 2026-12-26. A file of the changes shows 500 lines, because the list knows files and not lines. The cut line leads into the code, where every line is there and the marks of git stand beside them.
- In the palette the symbols that have the typed words stand first; servers, pages and decisions of the project stand in the finder too.

**editor-symbols**

- 2026-12-25. `@` and `#` in the palette are the symbols of the open file and of the project (⌘⇧O, ⌘T), ⇧F12 lists where a word is used. When there is more than one place to go to, the palette opens with the lines themselves (`command_palette::open_places`), and typing narrows them down.
- Without a server the palette says why there are no symbols instead of «nothing found».

**editor-terminal**

- 2026-12-25. Paths in a terminal (`terminal/pointing`): `Snapshot::whole_line` joins the rows that the grid wrapped, `ade_files::link::places` reads the path, the disk is asked in the background, and only a file of the project is underlined. The press goes through `PlacePressed` to `Cockpit::open_told_place`, the same way as from the chat.
- Not done: a path that a program itself broke over two rows is not joined.

**editor-text**

- 2026-12-25. The first piece of the editor: the text knows its language and its colours. Fourteen grammars of the kit and one of Dart; the name of a file gives the language (`editor::langs`). Nothing of it is on the screen yet. The grammars are about 18 MB by the probe, so they stand behind the feature `code` of `ade-ui`. It is off in a release until the page of code opens for everybody in 0.8.0: then `bundle-macos.sh` has to ask for it. `driver` turns it on, so clippy sees the crate with and without it and the tests run with it. Without the grammars the lexer paints every language it knows. By hand: `cargo run -p ade-ui --features code`, and the measurement of typing needs `--features code` too.
- The chat and the diff keep the lexer of Usta: it needs no whole file and paints a line of a diff.

**editor-tongues**

- 2026-12-25. A new crate, `ade-lsp`: a client for language servers with no crate of the protocol behind it. `wire` reads messages and passes over what a shell prints before them, `client` numbers questions, takes back those nobody waits for and always answers the server, `life` is a pure automaton (three falls in five minutes and it lies, ten minutes without a question and it rests), `book` sends only what changed, `place` turns UTF-16 into bytes, `pool::Servers` is one thread that owns every server: one for a root and a language, at most six, three of them of Rust.
- `Servers` never blocks: every question is a future, and dropping it cancels the question on the server.
- A server runs through the login shell (`Program::as_in_the_terminal`), so it finds the same programs as a terminal. It leads a group of its own, and the whole group ends with it.
- Tests speak with a pretended server, `tests/all/pretend.rs`: the test binary runs itself. No live server was started.

**editor-tree**

- 2026-12-25. The files of a project stand at the bottom of the sidebar, beside the commits (C-01), behind the door of the code. `ade_files::tree` reads one folder at a time in the background, in the order of a person, knows what git ignores and joins folders that hold only one folder. `ade_files::index` lists the whole project for the filter, `ade_files::rank` finds a file by a few letters, also typed on the other layout.
- `files::model` is the pure tree: what is open, the rows, a name being typed. `files::Files` reads, watches the open folders and follows git, the agents (`Cockpit::hands_now`) and the file in front.
- New, renamed, moved and binned files: the last deed can be undone. A tab goes with its file (`FileMoved`). A file an agent is editing, one with unsaved text and a folder of more than 20 files are asked about before the Trash.
- `Watch` can follow a folder too: it tells when something in it came, went or changed its name.
- To measure: `cargo test -p ade-ui --release --test perf -- --ignored --nocapture fifty_thousand_files`.

**editor-two**

- 2026-12-25. The second area (`editor/page/areas`) is one more open file beside the one in front. A press inside it, or its tab, changes the two over, so every command keeps working on the file in front. It closes with its file. When the sidebar takes the room, it steps aside and comes back with the second area.
- The room for tabs now counts the panel on the right: beside the chat they ran under it.
- Not done: one file in both areas, the areas after a restart.

**editor-typing**

- 2026-12-25. The second piece of the editor: typing. A bracket, a quote and Enter ask whether they are typed in code, in a text or in a comment. The kit answers with a parse of the whole file on the main thread, up to 5 ms for a key; `editor::typing` answers from the line of the cursor and from what is left open above it (`editor::opens`), and reads again only from the line that changed. In the probe Enter went from 9 to 1.7 ms in a file of 10,000 lines; `tests/perf/editor.rs` measures it in the real field with a budget of 8 ms.
- A file keeps its own indent: tabs or the step its lines have. An empty one gets the usual one of its language.
- SQL, C, Ruby, Java, Less and a Dockerfile have no grammar in the program and are painted by the lexer of the chat (`editor::lexed`).
- In Rust an apostrophe is not doubled, it begins a lifetime. In Markdown and in plain text nothing is doubled.

**editor-vim**

- 2026-12-26. `ade-vim` has no window: a key, a text and a cursor go in, one edit, a cursor and wishes (save, close, undo) come out. 475 lines of `tests/all/as_vim_does.txt` are what the real Vim 9.1 did with the same text and keys; a new command is added there the same way.
- Not there: marks, macros, `it` and `at`, blocks of columns, `:g`, `:e`, windows of Vim. `u` takes back a command together with what was typed after it: the window remembers the text before each command and walks the undo of the field until it stands there (`editor/vim/steps.rs`).
- Undo of Vim is kept for every file apart. The start of an insert goes along with lines the agent brings above it, so `.` repeats only what was typed. The text is copied once after a change, not at every key.

**editor-voices**

- 2026-12-25. The editor speaks with language servers, behind the door of the code (`editor::tongue`). A server runs code of the project, so it starts by itself only where the checks were approved; elsewhere a line asks once, and the answer is kept in `desk.json`.
- Mistakes go with the text while the server thinks. F8 walks through them when there is nothing to settle, the words of the one at the cursor stand at the end of its line and move nothing.
- What agents change on the disk is told to the servers from the state of git.
- F12 and a click with ⌘ go to the definition, resting on a word shows what the server says of it.

**ideas-collide**

- What a copy holds is git's own: commits after it left the trunk and what `git status` lists, so edits by `sed` or a formatter count. The events of the tools are used only for two sessions in one folder, where git cannot tell them apart.
- Two copies are compared only when they share a file. Then `ade_git::Trial` merges them for real with `git merge-tree`, with an index and an object folder of its own in the temporary folder: nothing is written into the repository, no hook runs. The places are the conflict marks git writes.
- What the trunk brought is taken off: a conflict with a newer `main` is not blamed on the other session.
- What the trunk has already is taken off too: when the two copies left the trunk at different places, the older one is first merged with the newer place, so a branch that was squashed into `main` and still stands open meets nobody. For a session on the trunk itself the same is asked of its commits.
- The result is kept as long as the shared files stand as they were, so an agent that edits other files costs no merge.
- Locks and generated files (by name, or `linguist-generated`) are told only when they collide.
- Known: work on the trunk itself is counted from where Usta first saw the folder; two clones of one repository are not compared. A squashed branch and a copy that has not taken the new `main` yet are still told: that copy will collide, with `main`.

**ideas-fork**

- 2026-12-26. **A conversation goes on in a session of its own** (`cockpit/slots/forking.rs`, door `Part::Fork`). Claude Code makes the copy, Usta writes nothing into its files: `claude -p '/goal clear' --resume <id> --fork-session --session-id <new>`, with `--resume-session-at <answer>` for an earlier message. No model is called. Then the new session starts as every resumed one, with `--resume <new>`.
- **Why `/goal clear`:** a goal of a session that is closed comes along with `--fork-session` (seen on 2.1.358: the copy said "Goal cleared: …"). The file of the original did not change by one byte, so its goal stays.
- Seen live on 2.1.358 with Haiku in a scratch repository: a copy cut at the first message knows its word and not the second message; made from another worktree of the repository it runs there; the original has the same hash before and after.
- The place in the conversation is found in the transcript by the words and the time of the next message (`ade_bridge::answer_before`). When it is not there, for example after `/clear`, nothing starts and Usta says so. Nothing is guessed.
- `StoreAsk::Fork` copies the rows of the chat with ids of their own (`EventId::derived`), so nothing of the copy shows in the original. What the original had spent is not counted again. An older host does not know this ask: then the chat of the copy begins empty and says so.
- In a worktree of its own the copy begins at the commit of the original and takes its uncommitted files along (`ade_git::bring_edits`), but only when it goes on from the last message: the files of an earlier moment are not known. A file that cannot be put does not stop the others, is left as the commit has it, and is counted among those that stayed. What stayed is told in a line. A session that already has a worktree always gets a new one.
- Text from strangers in the conversation is remembered for the copy too, so the guard asks there as in the first one.
- The menu asks for the copy only after it has closed: with the keyboard still in the menu Usta would take the person for gone elsewhere and leave the new session in the background. A test of the menu found it.
- No checkpoint of its own for a goal: `/goal` fires `UserPromptSubmit`, so the point is taken already. The goal card got the sign that leads to it.

**folder-trust**

- **Trust in a folder** (`ade-git/src/trust.rs`). `git clone` brings no `.git/config`, an archive, a shared disk or a USB stick does.
  - What was proven before the change, by only looking at such a folder the way the window does (`strange_config.rs`, 22 kinds of settings, 22 readings, on Linux; the same calls by hand with git 2.52 on macOS): `filter.*.clean` and `filter.*.process` ran in `snapshot`, `changes`, `secrets_unkept` (gix) and `to_commit` (git); `core.fsmonitor` ran in eight readings, even in `ls-files` for the list of files, and in the watch itself. Both also from a submodule and from a linked worktree, the filter also from `config.worktree`, `include.path` and `includeIf "hasconfig:…"`. `core.sshCommand`, `credential.helper`, `core.askPass`, `remote.*.uploadpack`, an address `ext::` with `protocol.ext.allow`, `merge.*.driver`, `filter.*.smudge`, `gpg.program` and the hooks in `.git/hooks` did not run while the folder was looked at; by hand they ran at a fetch, a merge, a checkout or a commit. `diff.external`, `diff.*.command`, `diff.*.textconv`, `core.pager` and the editor never ran: every diff of Usta says `--no-ext-diff --no-textconv`.
  - One gate: `repo::open` and `run::Git::command` both ask `trust::allows` first, so no call of git and no reading by gix can pass by it. The config is read with the parser of gix, includes are followed whatever their condition says, submodules are found by the index. A config that cannot be read closes git as well; an index gix cannot read closes only the calls of git itself, because gix finds no submodule there either and the history stays readable. What was read is remembered by the stamps of the files, a second look costs a few `stat`.
  - **Never started instead of asked about**: `core.fsmonitor` is switched off by the environment (`ade_core::git_starts_nothing`) in every git Usta starts, also the two outside of `ade-git` (`brief.rs`, `gates/state.rs`). It reaches submodules too. The price: a big repository with the watcher of git is read without it.
  - **What counts as usual** (`trust/usual.rs`) and why: Git LFS and git-crypt, exact words and a program by its bare name or in a folder of installed programs, because the archive cannot put a program there; `core.hooksPath` inside the project (husky, lefthook, `.githooks`), because it can do no more than `.git/hooks`, which every program of git runs as well, and both run only when the person commits, pushes, merges or starts a session in a worktree; `ssh -i <key>` with harmless options; the usual keepers of passwords, `gh` and `glab`; `gpg` and 1Password; `merge.ours.driver = true`. Any sign of a shell (`;`, `$`, a new line) makes the line strange. `nbstripout` is asked about: `python -m` takes a module from the folder itself.
  - Also asked about, by the documentation of git and not tried: `core.gitProxy`, `core.alternateRefsCommand`, `gc.recentObjectsHook`, `hook.*.command` (git 2.52 does not know it yet), `gpg.*.defaultKeyCommand`, `remote.*.receivepack`, `remote.*.vcs`, `lfs.extension.*`, `lfs.customtransfer.*`.
  - **Settings that lead git to another server** are asked about too: `http.proxy`, `remote.*.proxy`, `http.curloptResolve` (tried by hand, git talked to the other server), and by the documentation `http.sslVerify = false`, `http.sslCAInfo`, `http.sslCAPath`, `http.proxySSLCAInfo` and `http.saveCookies`, each also for one address (`http.<url>.*`). Not asked about: `url.*.insteadOf` and the address of `origin`. They can name any server as well, but the keeper of passwords gives a key only to the server it belongs to.
  - The answer is kept in `trusted-folders.json` of the data folder: the folder of the repository and a SHA-256 of every line, never the line, which may hold a password. A new or changed line is asked about again, a line that went is not. One answer serves all worktrees.
  - While git is closed: `is_repository` and `has_commits` still answer, so nobody is offered to begin a new repository; secrets are looked for by walking through the folder; the night does not start an agent there.
- **Trusted folders in Settings** (`settings/trusted.rs`) stand under Projects, because Settings has no chapter about safety. Without a trusted folder there is no row. Forgetting needs no question: the next call of git asks again.
- **The card of a commit names the private file** (`Wish::private`). The name is looked for again when the card is made (`server/looks.rs`), only for a command with `git add` or `git commit`. Such a request cannot be allowed on Home, where the line would be missing.
- **Copies of the store** (`store/copies.rs`): older than 30 days go once a day (`Tidies`), all but the way back go together with a deleted session or project. The way back is the newest copy with an older schema.

- **`gh` and `glab` count as the net** (`guard/downloaded.rs`): `gh gist view … | sh`, `gh api … | bash`, `gh release download … && sh i.sh` ask like `curl … | sh`. What they say of this Mac (`completion`, `auth`, `config`, `alias`) stays quiet, so `eval "$(gh completion -s bash)"` does not ask.
- **A command ends in the chat also when its secrets are not found in time** (`engine/hushed.rs`). The search through a folder has five seconds. After that the end of the command is told with its output hidden, and the search goes on beside and still teaches the bus. Before, a search of ten to fifteen seconds (a huge repository, a disk on the net) made the supervisor raise the session again, and the end of the command was lost without a word. A search that falls hides the output too; before, it let it through.

**forge-mend**

- The host does it (`ade-host/src/queue/mends.rs`): it follows the PR with a keeper of its own, reads the logs of the failed checks, and types them through `Desk::delivers` with the key `repair:<PR>:<commit>`, so one commit is sent once, whatever happens in between. The rule is `ade_core::forge::Repair::next`, the memory `forge_watch` and `forge_repairs`.
- Only the names of the checks and their logs are sent. The title of the PR, comments, reviews and issues are neither read nor sent, a test holds both.
- `OwnWords::of_a_repair` is the fourth way Usta may begin a turn (`tests/all/ways.rs`).
- The window asks with `BusEvent::Mends` and hears `BusEvent::Mending`. Without a host the button is not there.
- Asked for again after it stopped by itself, it gets three new tries; a message that never arrived is looked for in the conversation before it is typed again. Once off, the host asks the server nothing more.
- A log the server does not give is asked for again after two minutes, or when its limit ends, and the line says that it is waited for.
- `AgentIs` names who holds the repair after the message: the agent left, reached its limit, waits in the chat. After a restart the host recalls from `queue_sends` when the last message was heard. Asked for again after "it committed nothing", the same commit gets one more message with a key of its own (`repair:<PR>:<commit>:2`).
- A PR a window follows (`BusEvent::Forge`) is let through by the host now: before it was refused and every news of it stood in the journal as an error.

- `guard/downloaded.rs` follows what came from the network through one command: a pipe, a substitution, a name, a file. `shell_steps::linked` tells what feeds a step and what stands inside it. The rows go both ways in `guarded/commands.tsv`.
- The log of a check goes without the mark of a stranger's text, so the night does not stop at every command (decision 28). The question says who else may write in a log.
- `gh run view --log`, `--log-failed`, `gh pr diff`, `gh release view` and the logs of jobs mark the session (`guard/foreign.rs`).

**ideas-blame**

- Where a line comes from is replayed, not guessed (`ade_git::why`): the text of the file at every point of the chat, and between two points the edits of the agent, laid in their order. What an edit does not explain is a command or a formatter ("not by an edit"), what changed between two turns is the person's, and where another session works in the same folder it is "not known".
- What changed in a turn and by no edit stands in a group of its own, never under the message as work of the agent. When the person saved the file in the editor meanwhile, that is said.
- A check is looked for past the next message too and is then called later. For a change at an unknown moment only the check at the end of the turn or a later one counts.
- A block that moved keeps its message: two lines and 24 letters are enough to know it again.
- The reading starts with the click, so opening a diff costs nothing more; the test has a file of 10 000 lines and twelve turns.

**editor-door**

- 2026-12-26. The door of the editor is open: `Part::Code` in `closed.rs`. To shut it again, give `is_open` back its look at the release for `Part::Code`.

**night-signs**

- 2026-12-26. `Mend::need` (`ade-host/src/queue/mends/one.rs`): checks that run and a push GitHub has not seen yet are work for the Mac. Checks are waited for 6 hours, a push 10 minutes; under 20 % of battery the Mac may sleep as before.
- The list of points is merged, not replaced (`Backs::learns`): what came while it was read stays, what was known before and is gone from the disk goes.

**home-still**

- Time on a Mac of GitHub, nine rounds, v0.5.1-beta.28 to 1aecc68b4 (0.7.0): the chat, Home at work, two chats and the start are within 10 %, Home at rest is 12 % slower with an agent and 13 % without. The two changes below came after it, their time is not measured.
- A third of a frame of a resting window went into the letters of code beside the page (`field/`). What is written there is kept until a width or a height changes, and the shaped lines too while no agent works and the pointer is away. `field::tests::what_is_kept_is_what_would_be_written_anew` changes every fact of the scene and compares with a field written anew; a new field of `Scene` does not compile until it is named there.
- `Cockpit::collisions()` is asked at every draw of Home. For every pair in one folder it gathered, sorted and copied the files both had changed: 739 million instructions a frame with 48 sessions of 1,500 files. The files of a pair are kept with what they were read from, the edits of each, the folder and the view of git (`cockpit/collisions/shared.rs`), and are compared again when one of these is another.
- `app_run::a_door_held_by_a_stranger_is_told_until_it_is_free` fell on Linux by chance: `alacritty_terminal` 0.26.0 drops the last words of a program that ends while the window holds the terminal, for the read ends there with an error (`event_loop.rs`, `pty_read`). By its source a Mac keeps them. The command of the test waits a second before it ends: 144 of 144 passed, twelve at once.

**final-hooks**

- **The hooks travel with the agent** (`Installer::guards`, `for_one_session`, `Kit::for_the_queue`). The groups of `.claude/settings.local.json` go word for word into `--settings` as well, for the window and for the night. Seen live on Claude Code 2.1.358: the same command text in both places runs once, even when the timeout, the caption or `async` differ; another text runs twice. So the text of a command must stay the same in both places, `a_session_is_given_the_hooks_of_the_file_word_for_word` holds it. The lines of 0.7.0 are the same as today's, nothing speaks twice after the update.
- **The file stays**, for a `claude` somebody types in a terminal session. It is put right (`Installer::mends`) before every start of Claude Code, on the thread that opens the terminal, so the agent never reads older lines. A terminal session puts it right when it opens. When Usta looks at the folders (a page is opened, the window comes to the front), a wiped file comes back (`cockpit/wiped.rs`). A folder that is gone is not made again, a file with a mistake is left as it is, what the person took out in Settings stays out until Claude Code is started there.
- **The night takes the hooks from the host itself**, not from the kit a window left, so a kit written by an older window cannot start an agent without them.
- **The line is 8 to 9 KB.** zsh and bash do not print it (tried in a terminal, also when the program is not found). `ps` shows it; it holds paths and no secret. fish reads two backslashes in single quotes as one, so a backslash goes as `\u005c`.
- **A status line of the person or the team** keeps its place: such a session is given the hooks without our line.
- **The status line is no sign that the hooks live** (`engine/post.rs`). Alone it does not open the composer: the start says that Claude Code has not answered, with "Start again". After a hook spoke it carries a long thought for ten minutes, then "No news from Claude Code" comes three minutes later.

**final-quit**

- 2026-12-26. **What a leaving window counts** moved to `quit/holding.rs`. A session counts when a terminal runs in it or when a guest is active in it (`Cockpit::has_a_guest`, not `has_agent`: the stand-ins of a demo must not hold the Mac up). A guest at rest is stopped without a question, as Claude is.
- While the history is shut the window has found no terminal of the host, so `apart::living_unseen` asks the link. `Some(n)` counts as terminals, as at ⌘Q, for the update and for the end of the Mac's day. `None` (another protocol, a silent host) is `Holding::is_unknown`: only the update asks then, because it ends the host with everybody in it; ⌘Q leaves the host alone.
- With a host the question about files comes first and goes on to the question about agents. The second one is opened by `window.defer`: Enter answers a dialog before it closes, and one opened at once would be closed in its place.
- `Link::living()` counts guests too: `Welcome::guests` says how many sit at the host, a frame `Guests` tells every change. An older window skips the frame, an older host sends no number and has no guests.

**final-stop**

- **A turn the person stopped is not its end.** Stop in the chat, Escape and a question closed in the terminal all come as the hook `Interrupt`. The bridge writes `TaskSession::stopped_at` and keeps it until the person writes: with a helper in the background the session goes on as `Working`, and the turn Claude Code begins when the helper reports is nobody's word. `Sight::news` turns the mark into `QueueNews::Interrupted`, and the task is `Asked` for the reason `Person`: no new step and no new words, "You stopped it." was there. A stop during the checks is the same, not a failed check.
- `QueuedTask::was_interrupted` is what nobody may go on from by themselves (N-13): it is not put aside with the others when the host rests, an agent that ends then ends the task as stopped by the person, and after a restart of the host the agent comes back to its conversation and is told nothing (`Rise::StandsBy`). If the window has already brought it back, the queue goes along with that one instead of starting a second.
- **One copy for several tasks never worked.** The copy was leased to the session of the task that began it, and the next session was refused with `SlotTaken`, so a task "in the worktree of the task above" was told as "The worktree was not made" the moment its turn came. `Pool::hands_over` gives the lease from a finished session of the same copy to the next one and touches no file; without it a copy with uncommitted work could not be given at all.
- Who shares a copy is told by `began_its_copy`, up the chain of `SameCopy`. One works there at a time: the next waits (`AfterTask`) while another of them is at it or while the person goes on in the chat of a finished one, and the agent of the finished one ends when the next begins. The copy is kept while somebody still comes to it, also after its first task was seen.
- Only a turn that began after the stop can end such a task, so late words of the stopped turn do not. The mark is not kept in the store: after a restart of the host the helper is gone with its agent, and the reason of the task says enough.
- **A SQLite file in a worktree is written over only if Usta made it, or if it lies there as Usta brought it** (`base/brought.rs` reads `slot-N.brought.json`, the files of `.worktreeinclude` and the cloned folders; the format is held by a test of the host that goes the whole way). Rows that are still in `-wal` or `-journal` count as data. An empty file does not. Everything else is `Trouble::WasThere`.
- Turning the databases off keeps the record of a file for the same work. For other work in the same worktree the claim is dropped: whose file it is then, nobody knows.
- `Bases::known_to` tells an unreadable record from none: it closes the common base as an unreadable list does. The host asks it after a restart and has the morning say that the worktree had no database of its own.
- A record that could not be written is `Trouble::NotWritten`. `Yard::equips` refuses such a worktree for everybody, the queue and the window alike: after a restart nobody would know its database, and its checks would go to the common one.
- A link in the place of the file holds no data: the worktree gets a file of its own instead, also when the link came after Usta had given one.
- **A variant is the exception to waiting:** its group is compared only when every variant is over, so a stop in its chat is `Stopped`. Its agent stays for the same minute as after an ordinary end.

**board-beats**

- 2026-12-26. **A pass is told only while the checks hold** (`Proof::checks_of_the_project_hold`). The bar took a bare `GateStatus::Passed` over an open proof, so a turn that was stopped, or an edit of the person, stood beside "Checks passed". The bridge now forgets the pass of an earlier turn when a turn is interrupted, fails or goes back to a point (`forgets_the_pass`, `files_went_back`).
- `cockpit/collisions/book.rs`: a copy that could not be read keeps what was known of it; before, one failed read took the row off Home and folded it.
- The demo of three devices in the tests runs by the frames of the window (`Beats::by_hand`), not by the wall clock: on a slow machine the run ended before its pictures were drawn.

**first-state-1**

- 2026-12-26. **Who says whether work is checked**: `evidence.rs` of the window, `Checked::of(session, judged, pass_is_over)`. `Judged` is what a `Proof` says, kept beside the proof until the proof or the tongue changes (`cockpit/proofs.rs`), so a draw of Home reads it and does not count it. The bar, a row and Home ask this one function; Changes shows `Judged::evidence` whole.
- `Passed` of a session is believed while the last known proof, even one of an earlier turn, still holds (`Cockpit::pass_holds`), or while checks of this turn are newer than that proof: the proof comes half a second after the turn.
- A proof counts for the last turn that did something: turns that only read, by tools or by commands, keep it (`Turns::last_worked`).
- A save in Code ages the proofs of the sessions of that folder at once (`Cockpit::a_person_saved`), also in a folder without git. An edit from another program is seen when git of the folder is read again; then the proofs of all sessions at rest there are read, not of the open chat alone.
- What fell is known to `CockpitState::fell` beside the moods of the PRs, so that the sidebar, Home and the count in the bar put the session in one place.

**papers**

- One train carries the code of 0.8.0 to 0.11.0, a release differs by the doors that are open. A note of a branch is folded into the journal with the release that opens its door, the rest waits in `docs/notes/`.
- The three films are the code with an edit of the agent, a conflict and the reason of a line (`news/clips/{code,conflict,why}.json`).
- The test of the wing in About reads the newest line of `about/versions.rs` by itself, so a new version needs no new numbers in the test.

### 0.9.0: one pass over all that waits, before and after, a rule out of a message (2026-12-26)

**ideas-triage**

- 2026-12-26. **One pass over all that waits** (`ade-ui/src/triage`, door `Part::Triage`). No new page and no new key: ⌘⇧A, the counter "N need you" and the menu lead into it, each matter is answered where it always is (the card, the notice, Changes), so a request that cannot be undone asks for the same attention as in the chat. One alone is opened as before, without the strip.
- The model is `triage/run.rs`, without GPUI: requests, questions, falls, changes, PRs, within a kind the longest waiting first, what is in sight first among its kind. What is new comes last. A card that somebody answered in the terminal leaves the count, what is no card counts as decided once it is gone, a lost answer comes back at the end.
- **A key that answered one card never answers the next** (`triage/hands.rs`): while Enter is held, its repeats reach nobody, and neither does a press within 300 ms after the next one came. A key-up that nobody heard is over after 2 s. The same holds for Space and the digits.
- **Nobody is led away who writes**: while words that were typed at this matter stand in a field, or a key went into a field or a terminal within the last 2 s, the pass waits, also when the agent went on by itself. An old draft does not hold it.
- Within a kind the longest waiting comes first, also among the cards of one session: until now ⌘⇧A began with the newest one and went round in a circle.
- The side panel opens for changes and pull requests and is afterwards as it was. Going to another session or page by hand ends the pass without a word.

**ideas-before**

- `ade_board::looks`: `calm` takes a step's picture once three looks agree and remembers what moved between them; `changed` finds the places (cells of about 1 % of the short side, joined within two cells, then to the pixel); `pairs` and `accept` keep what the person accepted in `looks/<project>/<scenario>/<device and variant>/`. Two pictures are a pair only with the same size and mood (theme, text size and language as the device says, `Device::mood`).
- Everything a turn has played is one `Comparison`: a second scenario adds to it, the same scenario on the same device replaces its own part. A look is named by run, lane and step (`LookAt`).
- A screen without a picture says why (`StepState::no_look`: never came to rest, a value that is never written down, the step did not pass, the run did not get there). The line then has no green mark and says "Compared 2 of 5 screens", or "3 without a picture" beside the changes; the hint names the screens.
- An accepted look remembers the branch it was accepted on. A branch is compared with its own look, a new branch begins from the last one accepted anywhere; eight branches are kept for a step.
- A run takes pictures only while `Part::Before` is open (`BoardView::keep_looks`): one for each screen, after the last check before the next act. It costs three screenshots and two pauses a screen.
- No picture is taken when a value that is never written down may be on the screen, or when the private fields cannot be read. Private fields are painted over before the file is written.
- Live proof: branch `live/before` plays one scenario ten times without a change and once with another button on a page, a simulator and an emulator (`looks_live`).

**ideas-point**

- `ade_devices::Sketch` is the screen for a person who points: flat parts with their place as shares of the picture, made from the tree of iOS and Android and, for a page, from the accessibility tree and one `DOMSnapshot.captureSnapshot`. It has no field for a value, so what is typed cannot get in. A field is private by its kind (`secret`, `type=password`, `autocomplete`) or by its name (`names_a_password`, one list for the tools and for pointing).
- `Sketch::shot` cuts the part out of the live picture (`Picture::cut`, only its own rows are read) and paints over every private field that lies in the cut.
- A click does not give the element at once: the screen is read once more after the picture, and the element is given only if it and every private field stand where they stood before (`Sketch::stands_still_in`, 0.3 % of a side). A moved screen is taken again, three times at most, then the line says "The screen has moved, click once more". A screen that never rests (a film) is given on the third try only if it has no private field.
- A field without a name of its own is private when the words before it name a password: a page in the browser of Android gives a shown password that way.
- What goes to the agent are two files in `given/<session>/`: `element-….txt` (role, name, what it is inside of and beside, identifier or selector, place, device and ref for the tools of usta) and the picture beside it. `enclosed` writes both for the one picture and shows only the picture again, so a chip is one thing everywhere.
- Reading for a person does not count as reading by the agent: `Device::sketch` goes past `Common::looks`, so no session is told to read again.
- Live proof: branch `live/point` runs `pointing_live` on a page in Chrome, in Safari of a simulator and in the browser of an emulator.

**ideas-broke**

- The search is a halving over the points of a chat (`ade_core::broke::Search`): equal states count once, a red place is run twice, and before a message is named the last green and the first red place are run until seven repeats agree. 16 messages take 5 places and 13 runs at the most; what the checks of the chat already said makes it 9. Simulated with a check that fails at random: at 50 % one search of 135 names somebody, at 10 % one of 10 000 (Python, 20 000 searches each); the test holds 100 of 10 000.
- The copy (`ade_git::Apart`) is a repository of its own that borrows the objects of the project. Nothing is written into the `.git` of the person except the points Usta keeps there anyway. Ignored files come along as clones of APFS; without clones 200 MB of them.
- A place is "could not be checked" when the check does not start, runs out of time, does not build, or misses a private file or one its output names. What does not build is read from the sayings of 38 tools; a tool that is not in the list counts as failed.
- What a search leaves after a crash is cleared at the next start (`~/.ade/apart`, a lock beside each copy says whether somebody still works in it).
- A copy that contradicts the chat names nobody: where a check passed in the chat and fails in the copy, the answer is "does not work in a separate copy". Without such a record, a check that is red everywhere is said to be either older than the chat or not at home in a copy.
- What leads to the folder of the project leads into the copy: links, a Python environment (its programs, `.pth` and editable installs), paths in `.env` and in the variables of an own database. A file in the project that is a database is therefore a clone. The folder is known by every name it has: its real path, the name it was opened by, and on a Mac the path without `/private`.
- The check gets the variables of the worktree (`env_of_a_copy`); when they cannot be read, nothing runs. A database on a server is the real one, and the offer names it before the press. `COMPOSE_PROJECT_NAME` is one of the copy, and its containers, volumes and images go when the search ends; after a crash of Usta they stay.

**ideas-rules**

- The agent notices the repeat, not Usta: it calls `suggest_rule` with the rule, its files and the person's own words from two messages. Usta looks for these words in the messages of the session (`cockpit/rules/heard.rs`). Quotes, pasted blocks and files do not count, so a wish from an issue or a page never becomes an offer.
- The offer is a trace of the tool itself, so no migration was needed: the card is made from it again after a restart, a refused one stays away, a kept one says so. A kept offer is remembered by its own id with the file it became (`<home>/kept-rules/<project>.txt`, the last 200), so an offer saved in other words is not asked again, and one whose file is gone stays away.
- A No is remembered in the words of the agent, not in the edit of the person: the agent would offer its own words again.
- Until the person answers, the agent is told that it is no rule yet: wait for the answer, what the person said before still holds.
- A message of nothing but a quote or a pasted block opens the form with its words; a paste longer than a rule opens an empty form.
- The rule goes into the folder of the project, not into the worktree of the session: a new session there reads it at once. Worktrees get it with the next commit, and the saved card says both.
- Two wishes are alike by the first letters of their words and by whether they forbid (`knowledge/alike.rs`): "не трогать сгенерированные файлы" and "не трогай сгенерированных файлов" are one rule, "always" and "never" are not.
- A contradiction is found by the search of Knowledge, so only for code in backticks and for numbers.
- Behind the door `Part::Rules`. The commit that opens it also tells the lead agent about `suggest_rule` (`orchestrator.txt`, `by-size.txt`); until then the agent asks as before.

**ideas-aside**

- 2026-12-26. **A question on the side** (`cockpit/side_talk.rs`, door `Part::SideTalk`). It is Claude Code's own `/btw`, typed into the agent's terminal by the press of the person, and nothing else: no request of Usta's own. It answers from what is in the conversation, without tools, mostly from the prompt cache.
- **The answer is not read from the screen.** Claude Code answers with a helper of its own, and `SubagentStop` with an empty `agent_type` brings its last words (documented on the hooks page, seen on 2.1.358 with Haiku, while a command ran: 1.2 s, no line in the transcript, the next turn did not know of it). The bridge tells it as `BusEvent::Whisper`, which nobody keeps.
- **Prompt suggestions are off in the sessions that Usta starts** (`CLAUDE_CODE_ENABLE_PROMPT_SUGGESTION=false`). They end with the same hook, so one could be taken for the answer; nobody sees them in the chat, and each is a request on the plan. To undo: `NO_SUGGESTIONS` in `ade-bridge/src/forwarder.rs`.
- While Claude Code shows its answer over the terminal, messages wait like before a start (`SendBlock::NotHeard`). 400 ms after the answer Usta puts it away with Space, and only when no request is open there. An answer that does not come within two minutes is said, with the way to the terminal; the Space that follows cancels the question, so no answer comes late under the next one.
- **Seen live twice** on 2.1.358 with Haiku in a real terminal, with the very keys Usta sends: the sheet comes, the hook brings the answer in 1.6 to 1.8 s, also while `sleep 14` runs and without stopping it, Space puts the sheet away, the next message reaches the agent as it is, and none of the questions is in the transcript.
- **What the live look changed.** (1) A pasted `/btw …` of more than 800 signs is folded by Claude Code into "Pasted text" and becomes an ordinary message of the conversation. So `/btw ` is typed and only the question is pasted: 1,879 signs were answered on the side. (2) A draft in the terminal was glued to the command and went to the agent, and Ctrl+U afterwards would have wiped it. Now Ctrl+S puts the draft by first (`Screen::holds_a_draft` reads the prompt between its two rules), and Claude Code brings it back itself after the question. Its shelf has room for one: with a second draft nothing is asked and Usta says why. (3) Stop while the sheet is open: Space, then Escape, interrupts the agent.

**first-state**

- 2026-12-26. `own-configs.json` in the folder of Usta keeps the text of each config as Usta wrote it (`ade_project::OwnConfigs`). The file is Usta's while its text is the same, letter for letter; the bridge asks it before it calls a file changed after the checks.
- A command takes a proof back when it may write or is a check that failed (`ade_core::leaves_the_proof_as_it_was`).

**first-screens**

- 2026-12-26. **The first day, the screens** (R-02). The minute of the demo has 35 phrases in `words/demo.toml` (`minute_…`); its script stays in English and `demo/scene/tongue.rs` finds each phrase by its English text. `the_minute_is_told_in_the_tongue_of_the_window` holds the two together. What the neighbours of the demo did before it began, their own chats, stays in English.
- The palette turns to the text only when neither a name, a conversation nor a decision has the word. A new file is offered only when the text has nothing either and the words may be a name; an Enter that was pressed before the answer never makes one.

**page-still**

- The page of code was measured for the first time with the page open: the figures of run 51849946079 (2.4 to 6.3 ms) were taken without it, a key cost 0.09 million instructions there. A letter in a file of 10,000 lines with 1,000 mistakes, 20 tabs and the chat beside it cost 60.3 million instructions in the frame a person sees, now 17.3: 37 went into laying every mark again (`editor/document/mistakes.rs`), 5.6 into the panel with the chat, which is kept now (`kept.rs`).
- `render_frame` of the kit draws the whole window past every cache. The measure of a key keeps that line and prints the frame a person sees beside it, `page_*_by_itself`; the second one closes C-09 (decision 31 of the lead).
- The tree of 50,000 files was never measured beyond its first line: a `uniform_list` is not known to the tests, the measure looks for the tree around it now.
- A large diff costs what it cost: against v0.5.1-beta.28 a redraw 48.4 to 49.2 million instructions, a scroll 52.0 to 54.2. A Mac of GitHub (M1, virtual) takes 9 to 11 ms for the redraw that takes 2.9 on the M4 Pro the budgets were written on.
- Home with 48 long talks took 28 % more time than v0.5.1-beta.28 at 2 % more instructions (nine rounds on a Mac of GitHub, f4052e3cd). It was memory: the reads that miss the last cache (callgrind, 4 MB) were 247 and 493 thousand a frame, and 180 of the 245 more came from `Cockpit::collisions()`, which walked the shared files of 60 pairs, 1,500 each, at every draw to sort them. In one folder nothing clashes by its make, so nothing is walked: 301 thousand, 86.7 million instructions against 86.9. The time after it is not measured yet.

**truth-090**

- 2026-12-26. A write during the checks is theirs only when a check that may write ran at that very moment (`ProvenCheck::may_write`, `cargo fmt` may, `cargo test` may not), or when the file was not there before them: it was born after the first check began, the agent did not edit it, and no point of the session taken before its birth holds it (`proofs/writes.rs`).
- A check Usta does not know, such as `./scripts/check.sh`, counts as one that may write. A file that is gone is told by its folder, so a deletion during any check is still forgiven.
- A lock file that `cargo test` rewrites was there before: after a new dependency the work is "not checked" until the checks run once more.
- A proof asks the notes of Code (`Checkpoints::last_saved_by_hand`) for the last save by hand since the request, both when it is written and when it is read.
- The feed tells who said "continue" by `TraceEvent::agent`, which the window sets to `usta`. It knows the press itself (`OwnWords::was_pressed`), keeps the last 200 of them in `layout.json` (`went_on`), and reads what the host typed at night from `queue_sends`.
- "login" and "логин" keep a request out of the offer, not a line out of the name of a commit: "Fix the login page" still names one.

**volumes-090**

- `broke/ground/clears.sh` takes away what carries the label `com.docker.compose.project=<name of the copy>`: containers with their nameless volumes, then networks and images by `down` without `--volumes`, then the volumes with the label. No name comes from the compose file.
- `Docker::volumes_met_in` asks `docker compose -p usta-apart config`: a volume whose name does not carry that project is shared with the project of the person, `external` ones too. They are told with the words and in the place of a base of `.env`. Without Docker or with a file that cannot be read nothing is said, and the check cannot bring such a volume up either.
- The line it replaces, `docker compose -p <copy> down --volumes`, spared a named volume too: with `-p` and no `-f` Compose does not read the file and takes the volumes by the same label (sources of 2.24, 2.40, 5.0.2, 5.1.0; seen live with 5.1.3). With `-f` the volume goes. Usta no longer leans on that.
- What stays true: a check that itself starts Compose brings earlier versions of the code to the named volume of the person (seen live). Hence the words before the search.
- Nobody else in Usta removes a volume: worktrees, own databases and the stand of the pictures never call `down`, `volume rm` or `prune`. An own database goes by `dropdb` of the name Usta gave it. A test reads the sources for it.
- The live test `broke_live` stands behind `#[ignore]` and runs on a branch `live/<name>`.

**every-start**

- 2026-12-26. **When GitHub is asked** (`release/known.rs`, `is_due`): at a start, unless it was asked in the last ten minutes, then every four hours. The owner opened 0.6.1 an hour after 0.8.0 came out and saw no feather: the last question was 18 hours old. "What leaves your Mac" says the same now.

**soak**

- 2026-12-26. **Four hours with twenty agents in terminals of the host, on GitHub's Mac** (the code of 0.8.0's train, a release build, stand-ins for Claude Code: 5 079 turns, a commit and a card now and then). The memory of Usta and its host together: 365 MB at the start, 386 after one hour, 390 after two, 391 after three, 396 after four. The last two hours grow by 0.9 % an hour, so it is a shelf; live heap 387 MB at two hours and 388 at four. Threads 58 to 59, open files 553 all along, no error of an agent. The host itself takes 2.5 MB. Before the host, on the owner's Mac (0.5.1): 422 to 446 MB.

**update-ahead**

- 2026-12-26. **Loaded ahead** (`release/ahead.rs`). When a look finds a newer version, the copy can replace itself (`Way::Itself`) and the switch is on, the download begins without a word. The bar says nothing of the version until it is ready, or until the try has failed: then stands "Update" as before, without an error. The proofs are those of the button: hash, signature of the image and of the app, notarization, and once more before the exchange. Nothing of the last run is trusted: a start asks GitHub again, compares the hash of the image that lies there with the answer and unpacks it anew.
- **Once for a version.** What broke off goes on from its place with the next look (a start, or four hours). A file that is itself wrong (hash, signature, version, macOS, does not begin) is thrown away and not asked for again until another version is out (`release_refused` in the layout).
- **A dear network** (`release/network.rs`): `nw_path_monitor` of Network.framework, called through `block2`, which Usta has already. Expensive, constrained, without a way or without an answer in 3 s: nothing is loaded by itself, and what is under way stops there and goes on another time. Whoever presses Update is asked nothing.
- **It goes in at a quit** (`quit.rs`, `makes_room_for_the_new_one`): after everything was stored and every agent stopped, a helper waits for the end of Usta, proves the copy again, exchanges the two and opens nothing. ⌘Q, the red button and Quit in the Dock count; logging out, a restart and a shutdown of the Mac do not, there is no time for a proof.
- Quit in the Dock lets an idle host go now, as ⌘Q did. It stayed behind before, and with it nothing could be replaced.
- **The way back after a quit.** Nobody watches a start that comes hours later, so the new version looks after itself: with the lock in its hands and before any window it starts a helper that knows its number (`Errand::LooksAfter`). If it falls before it has lived 5 s with its history, the helper puts the old one back and opens it, and that version is not put in place by itself again. What cannot run at all is found earlier: the unpacked copy is started once with `--begins`, which ends at once and opens nothing. Every later version has to know this flag, a test in `launch.rs` holds it.
- **Closed and opened at once.** The exchange takes a second or two and holds the lock of the data. Who is opened in between waits for it, up to 15 s, instead of saying that Usta runs already, and then becomes the new version (`release/turn.rs`).
- **A start tidies first.** The copy of the last run beside the app goes before a new one is unpacked there, and a copy in the making is held, so that no other start clears it.
- `scripts/update-trial.py` speaks to the bar again and walks this way too: it comes by itself, a quit, a new one that is killed at its first start, closed and opened at once.

**open-count**

- 2026-12-26. **An open counter without a server** (`ade_core::counted` for the rules, `release/count.rs` for the asking, `scripts/usage` for the page). Four files of the release `usage` are downloaded: `day.txt`, `week.txt`, `month.txt`, `first.txt`, and `download_count` of GitHub is the whole store. Chosen over a service or a server of our own, because then nobody, the owner included, holds anything about a person.
- **Who is counted: a released Usta that a person opened**, and nothing else (`release/count.rs`). The start has no flag at all, only folders; the window is not driven; none of `USTA_NOT_COUNTED`, `USTA_SESSION`, `CLAUDECODE` and `CI` is set, so an agent or a robot that starts the program is out; the number of the build came from a tag, and the bundle does not stand in `target/bundle`. Before the first request of a day the signature is checked in the background by `Signer::usta()`, the one an update is checked with. A bundle that fails is never asked for again in this run, and the line about the counter goes. A window of Usta has to be the active one. The marks lie in `layout.json` under `counted`.
- **`USTA_NOT_COUNTED=1`** is read from the environment of the program: `open --env USTA_NOT_COUNTED=1 -a Usta`, or `launchctl setenv USTA_NOT_COUNTED 1` for every start until the next login.
- **Our own downloads are written into `scripts/usage/ours.csv`**, one row a tag, and the page takes them away. Whoever downloads a released image to check it adds one there. `usage.csv` keeps what GitHub tells. Images before `v0.9.0-beta.36` are not read at all.
- **Never download `day.txt` and the other three by hand:** each time is a person on the page. Whether they are there is told by `gh release view usage`.
- **At most one visit a day.** The mark of the day is set before the request, so a failure is tried again the next day and not earlier. A week, a month and the first time are marked only when they came through. A visit ends at the first file that did not come.
- **Said first, counted later.** The line stands on the first screen, or once in What is new, and the first request goes ten minutes later at the earliest. Whoever has seen neither is not counted. So a release in which somebody updates to the counter needs at least one piece in `news/told.rs`, or the people who updated stay uncounted until the next one that has.
- Settings that cannot be read count as switched off: the file may say so.
- **The day is a day of UTC**, for the app and for the page. Then one Usta is never two in one day. The price: whoever works at midnight UTC is counted at that hour, and the page says so.
- **The page** is the branch `stats`, written once an hour by `.github/workflows/usage.yml` with the usual token of the run. `usage.csv` gets a row only for a number that changed. A reading belongs to the hour before it. `scripts/usage/test_page.py <folder>` draws a page of invented numbers.
- The tag `usage` stands on the oldest commit, so the release lies at the bottom of the list and is never the latest.
- GitHub stops the hourly run of a public repository after 60 days without any activity in it. It is switched on again under Actions.
- "What leaves your Mac" names the counter in three languages.

- `commit_hooks::a_hook_that_never_ends…` failed once on Linux without a change of ade-git: a killed orphan answers `kill -0` until the first process of the system has taken it. The test now waits for that, 30 s at the most, while the process itself would sleep for ten minutes.

**look-days**

- `trouble::comes_at` is a time as a sentence needs it: in Russian it brings its own preposition ("в 15:45", "завтра в 09:00"), so the phrases around it have none. After "до" and alone the bare `reset_time` stays.
- The dimming of a picked element waits for the flight through one shared cell (`glass::TakesOff`): the shelf sets it when the picture is first drawn on its way. Without a flight in 600 ms it goes by itself.
- Which agents are at a phone comes from `Cockpit::helpers_on`, not from the cursors: a cursor leaves after six seconds, its agent does not.

**look-ways**

- `scripts/shots.sh` gives every picture a temporary folder of its own: a rule saved in one picture stood as saved in all that followed.
- `Cockpit::message_of_a_point` finds the message of a restore point by the time, as `point_before` finds the point of a message.
- A kept rule is told in the words of its file (`rules/look.rs`), because the person may have edited what the agent offered.
- While git is read for the first time, the panel stays when the session is known to have changed files, so it does not slide in at every opening.

**morning-1**

- **Usta remembers that it let an agent go, it does not guess it from the exit.** `SessionChange::LetGo` is written before the signal: the session is `Done` without trouble and its last words are the fact `let_go`, so the decision lies in the store (no new column) and outlives the window and the host. `TaskSession::was_let_go` reads it. A turn that was cut stays `Cause::Cut`, a turn the person stopped stays "You stopped it".
- Every end Usta asks for marks the seat first (`Seat::lets_go`), and `End::by_usta` carries it to the window. The window then says nothing about the session: whoever ended the agent has already said what it is. Any other exit is told as before.
- Whoever was let go stays in the sidebar for three days or until it is archived, like the sessions that were open when Usta was quit, and its chat shows no "Session ended" and no Resume.
- An agent of the queue is not let go in the name of the session while the person has another agent in it: `Drive::lets_go` looks at the other seats first.
- A variant the person did not take is ended, not let go, and does not come back to the sidebar.

### 0.10.0: the phone, one task several ways, other agents, schedules (2026-12-26)

- `hearing::looks_around` is what both ways to hear the agents owe the window. `settle_at_the_host` had only `probe_devices`: `may_ask_docker` and `may_read_servers` came into the other branch alone, so with a host, the usual way, `Connections::finds` stayed empty and `looks` returned at once. A row offers "Check" only when there is somebody to ask.
- `Cockpit::keeps_its_end`: an archived session lets its branch go, but not the PR that is over. The keeper stops looking at it.
- `GitView::waits_to_be_sent` is about a branch of its own with commits that no server has. What is not checked stays "not checked": that comes before the sending.
- 2026-12-26. **What a released Usta could not do and no test told.** Every test and every walk used a window without a host, or one where the tools were given by hand. The first walk through the usual way found it: with a host Docker, the servers and the check of GitHub had nobody to ask. `history::` holds it now.
- **A check that ends in the millisecond of its last write.** `time::now` is in whole milliseconds and rounds down, the time of a file is exact. 17 of 60 runs of `make test` on an M4 ended in the same millisecond in which they wrote their report, so the write was "later" than the end of the check and counted as somebody else's: `proof_writes::a_report_that_the_tests_leave_is_theirs` fell twice on a Mac of GitHub. The times of files are now read by the clock of Usta (`proofs/writes.rs`, `by_the_clock_of_usta`).
**phone-link**

- 2026-12-26. **The phone, without its window** (`closed::Part::Phone` comes with the window). Remote Control of Claude Code is what links a session; Usta only asks for it, reads whether it stands and writes down what really happened.
- `session.phone` is the link, whether the person wanted it and when it was last seen. The link and its number are never stored. The engine is the only one who changes it: by the header `X-Usta-Bridge` of every hook of the main agent (two silent hooks in a row are a lost phone, `SessionStart` does not count), by `bridge_status` in the conversation, and by `UserReply::Phone`. A window may only say `Wanted` and `NotWanted`.
- The host types `/remote-control` (`ade-host/src/phone`) only after a person pressed "Send to phone" in that session, as `Why::Person`; `ways.rs` names the files that may type for a person. It goes once, when no turn runs, no menu stands and no card waits. Twenty seconds without a link are a refusal; a phrase it knows and that did not stand there before is believed after two. An unknown line is told as it is, never guessed (`ade-bridge/src/phone/refusal.rs`, samples in `tests/fixtures/phone`). The samples are written from the documentation and from the phrases of the program 2.1.358, not recorded from a refusal.
- **Two ways of a question**, `phone_asks` in the settings, read when the question comes: `held` (usual) keeps the hook as before; `shown` lets it go at once, but only when this very hook says that the phone is linked, and never for what a guard asks about. A shown card closes when the menu has been gone from the agent's screen for four looks of half a second. To make `shown` usual: `#[default]` in `ade-core/src/phone/asks.rs`.
- **Who answered**: `settled` in the payload of a permission and a question: `sent` (allowed here, nobody saw it run yet, only in a linked session), `here`, `elsewhere`, `against_mine` (denied here, it ran). An answered request stays with the engine until a fact comes: `PostToolUse` or its failure says it ran; `Interrupt` with `permission_denied`, another tool after one that works alone, or the end of the turn say it did not. An MCP tool never says that it ran, so the end of a turn proves nothing about it.
- A card that was open, or allowed and never seen running, when Usta stopped claims nothing afterwards: `TraceEvent::settled` clears who answered, in the store after a restart and in a branch of a conversation.
- **The second look (26.12).** A phone that went away leaves `phone.lost_at`; a link in the conversation counts only when it is younger, for the host and for the engine that reads the conversation late, so "Connect again" types the command instead of finding the dead link. The command never joins words that stand in the line of the terminal: the host waits until the line is empty and looks once more before Enter (`phone/known.rs::Next`).
- After "Disconnect in the terminal…" the phone is gone at the first sign: the line "Remote Control disconnected" under the last `/remote-control` (seen in the program 2.1.358, not live), or one silent hook. It is `Off` then, not lost.
- `Settled::Runs`: five seconds without a denial after an allow in a linked session. A fact still corrects it; a session closed meanwhile keeps "Allowed". For an MCP tool it is `Here` at once.
- A question that is open elsewhere is closed by another call of its agent only for a tool that works alone (`ALONE_AT_WORK`); a fetch is closed by the menu that went away or by its own result. A denied call that its agent tries again takes the old denial with it, so no alarm.
- A command that failed was allowed: `PostToolUseFailure` no longer writes "denied". A request the agent went past in the terminal is now "denied", not "cancelled".
- A sign-in by a long-lived token is a kind of its own (`Method::LongLived`), the phone does not take it.
- The Mac stays awake up to an hour for a question that the phone can answer, in a chat as in the queue.
- The migration adds `phone_wanted` and `phone_seen_at` to `sessions`; it is number 21 of the plan and comes after the one of the variants. `queue_tasks.phone` keeps its column: 0 as the setting says, 1 on the phone, 2 not.
- What only a phone in the hand can tell: a held question is seen there and its answer lets the hook go; the same for a question of a helper; a denial there; the consent of Claude Code on an account that never gave it, at night. The door was opened with 0.10.0 before anybody tried it so, and the changelog says it.

**phone-window**

- 2026-12-26. **The phone in the window** (`closed::Part::Phone`, shut in a release: no sign, no commands, no settings, and the words of the race stay as they were). `ade-ui/src/phone/`: `stand.rs` what is shown, `reason.rs` every lack with its words and its button, `card.rs`, `sign.rs`, `qr.rs`, `told.rs` the words of the race. `cockpit/phone.rs` asks and never types, but for one thing: "Disconnect in the terminal…" opens the panel of Claude Code, the person presses Disconnect.
- What is missing is known before anybody asks (`ade_bridge::phone::known_before`: the version, the sign-in) and goes to the host with the outfit, so a night without a sign-in for the phone starts its tasks without it and says so in the queue and in the morning.
- One pass over all that waits (⌘⇧A) shows the same cards, so what waits on the phone is read there and answered nowhere but on the phone or in the terminal.
- The card says what a wish waits for: the turn, or an empty line in the terminal. It looks at the line again a second after every word about such a session, the terminal tells nobody that it was cleared. In a turn "Disconnect" is shut and says when it opens; after the press the code is gone and the card says what is left to press. A toast promises "Press Disconnect there" only when the command went.
- A request that has an answer takes no second one, wherever the second is pressed (`Cockpit::is_answered_already`).
- Only a denial that was given in this window calls the person with a system notification when the command ran all the same; an old row of a race read again after a start calls nobody.
- The words of the phone are said in Kazakh too (`words/kk/phone.toml`), nobody has proofread them yet.
- What a guard asks about (`Guards::would_ask`: what is final, text of strangers, a secret in a commit) is held even when other questions are shown on the phone.

**variants-group**

- 2026-12-26. **Variants, the part without a window (V-01 to V-04).** One task is done by two to four agents, each in a copy of its own, from one commit. A variant is an ordinary task of the queue; what makes it one of a group lives beside it, in `ade_core::variants` and the tables `variant_groups` and `variants` (schema 20 of the plan, the last one here), so `QueuedTask` did not change. `plan_steps` came with the same migration.
- The host does the rest in `ade-host/src/queue/variants/`: it takes all copies or none (`Pool::acquire_together`), lets the usual queue run the agents, weighs each copy against the base when its agent has ended, and when all have ended runs the same approved checks in one copy after another and takes a picture of the page of each. It never names a winner.
- The base is the commit the project folder stands on, not the default branch: the form offers to commit first, and that would mean nothing otherwise. Undo: one line in `variants/orders.rs`.
- Checks and the server for the picture run with what the copy was given, `gates::run_with`: three copies whose tests share the common base would fail each other. A copy that leaves takes its own base along (`Yard::takes_the_bases_back`); one that comes back gets it anew when its session goes on.
- Who is not taken is saved at once as a keepsake: a point outside the project's own objects, under `refs/usta-kept/`, which the usual tidying of points leaves alone. On the eighth day `Pool::retire` compares the copy with the keepsake and lets it go only when everything in it is saved; whatever is not (an ignored file of its own, a file over 32 MB, a repository inside, commits no branch holds, an edit after the choice) keeps the copy and is named. The keepsake and an unpublished branch live 30 days more. Taking a variant whose copy has left brings the copy back.
- What a task takes of the plan is worked out from own numbers (`ade_core::forecast`): the middle half of the prices of finished tasks times the median of percent per dollar. Fewer than five of either: it says so.
- 2026-12-26, after the review. A copy comes back through `Pool::brings_back`: a copy that is already there gets its files as well, the keepsake goes only when the print of the copy is the one that was kept, and the folder is `ComesBack` in the store before anything is touched, so a host that fell in the middle finds `NotBack` and the group still holds the copy. Before files are brought into a copy that somebody may have written in, a usual point is taken.
- Usta forgets a branch only when it made it for the variant (`Lease::made_its_branch`, `Kept::made_its_branch`). A branch a variant merely stood on stays. A branch that came back with its copy counts as the person's from then on.
- What is known of a variant is of one turn: `VariantProof::looked_at`. A later turn lets size, checks, picture and words go, and the group is judged again when everybody rests; only what is not known yet is checked. The word of a judge carries its number, so a judge that was stopped says nothing any more, and snapping again waits for the judge of another group.
- When it cannot be read which base a copy has, neither the checks nor its server are run (`BaseNotKnown`).
- A test cannot see the real Chrome of a person: the host's pictures are tested with a pretended camera, the camera itself against a pretended browser (`web_snap`).

**variants-window**

- 2026-12-26. **Variants in the window, behind the door `Part::Variants`.** New session has "Try it several ways…" under the agent: two to four lines, each with a model, an effort and what to do differently, a bar with what it takes of the plan, and what stands in the way (files that are not committed, too few free worktrees, too little space). The comparison is a page of the middle column, `CenterView::Variants`, columns with one row for each fact.
- A group is one line everywhere. `cockpit/ways.rs` keeps a face for every open group, a session with the name of the task that stands in the lists in place of its variants, so Home, the sidebar, the count of who needs you and the badge of the Dock count it once. Its tasks leave the lists of the queue. A click on the line opens the comparison, "Open the chat" the chat of one variant.
- Nothing on the page says who is better: every button is neutral, the order is the number, only a check that passed or failed has a colour.
- "Remove…" on a variant that could not leave by itself never deletes what only it has: commits no branch holds get a branch, the edits a keepsake, ignored and large files are moved out beside the worktrees.
- Variants never count as sessions that collide: until the choice none of them is going anywhere, after it only the taken one is. The pass over what waits takes the card of a variant and opens its chat; a group that waits for the choice is left to Home.
- Copies a group holds do not count into the worktrees a person may have; every variant not taken has "Remove…" at once. "Take this" asks also when a finished variant works again, and one that works again cannot be taken until it rests.
- The demo has three scenes for the pictures: `variants` (all ended), `variants-home` (one line on Home), `variants-chosen` (the chat after the choice). Their two drawings of a page lie in `ade-ui/assets/demo/`.
- A take that was refused, or a folder that did not come back (`Folder::NotBack`), frees the buttons and says so under the columns; the keepsake is untouched and the take may be tried again.
- On Home a group at work tells how many have finished, not what the first of them was asked. In a column narrower than `variants::CHAT_FITS` only "Take this" stands at the foot, the head of the column opens the chat.

**final-retire**

- 2026-12-26. A copy without a branch comes back on a new `task/kept` from the commit it stood on, or from the base of its group when that commit is gone: the keepsake holds every file either way. What only a copy knows is wider than its HEAD: `retire::BEGAN_FROM` names the files git keeps for a rebase, a merge and a bisect, and a commit in them that no branch, tag or remote holds keeps the copy as loose commits do. "Remove..." gives each of them a branch with `git branch`, because `git switch` refuses halfway through a rebase.
- The words of a variant are the last message of its main agent, heard by the host from the bus (`Variants::hears`), not the sentence in the proof of its turn. The bridge writes a proof only for a turn that changed, checked or saw something, so an agent that only answered had no words at all.

**acp-link**

- 2026-12-25. **Another agent speaks through the engine of Claude, not beside it.** `ade-acp` reads ACP 1 and says every word again as an event of a hook (`Bash`, `Edit`, `Read`, `TodoWrite`, `Stop`), through `ade_bridge::Speaker`. Rows, cards, checks, `Proof`, points to go back to and the hiding of `.env` are therefore the same code. Way back: the crate `ade-acp` and `ade-bridge/src/speaker.rs`.
- JSON-RPC is read by hand and not by `agent-client-protocol`: a line is at most 16 MB and is skipped without being kept, ten lines in a row that are not of the protocol end the talk, words and answers keep their order.
- Small pieces of text are told together every 80 ms; a message longer than 256 KB becomes several.
- A message said while the session still opens waits for it.

**acp-host**

- 2026-12-26. **Guests live in the host** (`ade-host/src/guests.rs`). A window asks with `BusEvent::Guest`: it crosses as every other word, in order, counted, and is sent again after a break of the line. The turn goes on when the window is killed.
- Every process of a guest leads a session of its own, and the host knows its number: such a program cannot knock at the socket of the host, a host with a guest does not leave, and nothing is left behind when the guest ends.
- The number of a process is forgotten once nobody is left in its session or the number belongs to a process that began at another time (`leaders.rs`), so the end of a guest cannot reach somebody else.
- The store has one more column, `sessions.guest`.

**acp-cards**

- 2026-12-25. **One guard for every agent.** `session/request_permission`, `terminal/create` and `fs/write_text_file` go through `guards.rs`, the same decision the hook of Claude gets. Thirty commands of the table compare Claude, a request and a terminal, and all of it compares Claude and a title.
- “Always” is kept by Usta: the exact command or the folder, for this session. The agent hears `allow_once` and never `allow_always`. What the guard asks about is asked again every time.
- What an agent did without a question is a row “Did not ask”. If the guard would have asked, the turn is stopped and the session waits for the person: `RanUnasked`. Asked about one command and ran another: `RanAnother`. Both are noticed after the deed, and the words say so.
- Gemini gets a settings file of its own through `GEMINI_CLI_SYSTEM_SETTINGS_PATH`, when neither the Mac nor the person has one: no mode that allows everything, no "always" of its own. Nothing of the project or of `~/.gemini` is touched. The `BeforeTool` hook in it is **no protection**: Gemini CLI 0.74.1 calls no hooks in ACP (`acpSession.ts` runs the tool itself). The guard stands on the card alone.
- **Gemini never sends `rawInput`.** The command is the whole `title`, the folder and the reason stand in the text beside it (`[in src] (Build it) [background]`). `titles_are_commands` in `agents.toml` says so. The pretend agent has this manner (`gemini`), written from the source of 0.74.1, and the whole table of the guard goes through it. Of any other agent that names no command the card shows its words whole and says that Usta cannot check it, and no yes to it lasts.
- A card is made of the call as it came with the question. A yes to a change of a file is for that text only. A yes "for this session" never covers `.git`, `.claude`, `.gemini`, `.husky`, `.mcp.json`, a private file or a link that leads out.
- Through Usta an agent reads a file of the project without a card; a private one or one outside, by its real place, asks. One yes is enough until the turn ends.
- An agent that stands in a mode Usta does not offer is told to leave it, at the start and in the middle, three times at most.
- Antigravity is not in the list until somebody has seen it work.
- A card tells the whole of a command: another folder stands before it as `cd …`, variables that may change what runs as `export …`. A lasting yes is for that whole line.
- A file is written without a card only when its real place, behind every link, is a plain file of the project. `.git`, `.claude`, `.gemini`, `.husky` and `.mcp.json` always ask: what stands there runs later.

**acp-able**

- An agent says what it can when a session opens and while it works; Usta keeps it with the session and shows only that. Nothing is greyed out for it.
- A way that allows everything is never offered. An agent that begins in it is moved to one that asks.
- A picture goes to an agent that sees pictures. Any other gets a link to the file, and the plate says so.

**acp-window**

- Behind `Part::Acp`: New session has a menu of agents (Claude Code, Gemini CLI, Codex, Shell) and "Another agent…" with a name and a command, kept in `settings.json` as `own_agents`. "Another agent…" on one of your own opens it to be mended, "Remove from the list" takes it away.
- What an agent lacks stands in the form and above the message box with its own words, the command to copy and one button.
- The chat of another agent is the same sheet: its name instead of Claude, one word under the message for its mode, model and effort, which grows at its end as they become known, "May not ask" when nobody knows if it asks. One menu holds them all and scrolls.
- Permissions, Model and Effort leave the palette when the open session cannot do them.
- An agent cut off in the middle of its turn says so and goes on if it can; one that cannot stays to read.
- What it asks to see is offered only while it is not in sight: "See the changes" goes when Changes stands beside the chat.

**ideas-schedule**

- **Schedules live in the host** (`ade-core/src/queue/routine.rs` the rule without any I/O, `ade-host/src/queue/routines.rs` its keeper). `Routine::since` is the moment up to which everything is dealt with; what is due is counted from it in the zone of the Mac, nothing else is kept. The rule and the tasks it called are written in one transaction, so a fall in between neither loses a run nor doubles it. A test sleeps through a year at random for all nine choices of days: every hour is either run or told, never both.
- A run that is up to an hour late begins (the lid was opened at 09:20), later it is told as missed. Whether the Mac slept or Usta was closed is not known, so the words name both.
- `QueuedTask::call` names the schedule and the hour a task came from. Missed hours of one schedule are one line until somebody sees it.
- A finished run marks the older, unseen runs of its schedule as seen, but only those that were skipped or changed no file and asked nothing: one finding in the morning, the freshest. Runs with changes stay.
- The proof of a turn is published only when something changed or was checked, so a look around left nothing for the morning. Now the host remembers the commit a worktree began with; when it stands there clean at the end, the morning has `Notice::ChangedNothing` with the last words of the agent. After a restart of the host the beginning is not known, and nothing is claimed.
- A schedule is kept for long, so it holds no key: the host refuses a text with a known key or with a value of the project's private files.
- While a schedule is on, the host stays after Usta is quit, also when nobody works, and nothing is asked about it; idle agents end as they did. The Mac is kept awake for its hour as for a task with an hour: on the mains, from six hours before. After a restart of the Mac nobody starts the host before the window is opened.
- What the store did not keep is refused with `DraftRefused::NotKept`: the form keeps its words, a switch stays as it was, a removed schedule stays known. The same for a task of the queue.
- "Remove" turns the schedule off at once and deletes it ten seconds later, so quitting in between leaves nothing that runs. "Undo" turns it on again if it was on; a run that already waited for its place is not put back.
- Claude Code has `/loop` and `CronCreate`: they live in one session and only while it is open. Claude Desktop has schedules, without the queue, the reserve and the checks.
- N-13: `docs/VISION.md` names the schedule, `ways.rs` holds the words and that a schedule says nothing once it is off.
- Migration: `queue_routines`, two columns in `queue_tasks`.
- The door is `closed::Part::Schedule`.

**ideas-database**

- **A base for every worktree** (`ade-services/src/base/`). Found without guessing: a variable of `.env*` in the root of the project that holds an address on this computer, whose port a service of its own compose file publishes; and files git ignores that begin with the head of SQLite. Everything else is `Unsure` and is named. Separate variables (`DB_HOST`, `DB_NAME`) are named and not copied; `.env` of subfolders is not read yet.
- The person turns it on for the project (`Approvals::approve_bases`, beside the approved commands, outside of the project). When the addresses change later, nothing new is made before they say so again.
- A worktree `slot-3` gets `harbor_dev_copy_3` through the same variables, with the data of the common base at that moment (`pg_dump`, `mysqldump` inside the container; the backup of SQLite, so a base in use is copied whole). The same work keeps its data: the session that holds the worktree, on whatever branch it stands, the task that goes on in it, and a new session on the same branch. Other work begins anew, a removed worktree takes its base along; if the server sleeps then, the next tidying does it.
- **A worktree never falls back to the common base.** Its variables always name its own base, also when that one could not be made: the program fails with "does not exist" instead of writing into the common one. A variable whose address can no longer be read (put together, two answers, gone) leads to `no-database-of-its-own.invalid`, a name no network resolves. The window says why, the morning says it for a task of the queue.
- The checks on Stop and the check after a restart get the same variables (`ade_services::env_of_a_copy`). When they cannot be read, the checks do not run and say so.
- When the list of approved bases cannot be read, nothing is dropped: a worktree keeps what it had, a new one gets addresses that lead nowhere.
- Turning it off asks first and names the bases that go. They go when their sessions open again, because an agent may be at work in one now. A base taken off the list alone goes with its worktree.
- A base over 500 MB is not copied (`pg_database_size`, `information_schema`). The making of one is written down before it begins, so what a stopped copy left behind is Usta's to make anew or to drop; inside the container `timeout` ends it before Usta stops waiting.
- Usta drops only what `slot-N.base.json` says it made. A base of the same name that somebody else made is left alone and named. The record holds no address and no password.
- The variables reach the agent, the setup and Run. A program that reads `.env` over the environment (`override: true`, `source .env`) goes to the common base; that cannot be seen from outside.
- `ade_git::bases_are_given`: a given SQLite file does not keep its worktree from being removed, however it changed.
- Checked with real servers on a branch `live/…`: `crates/ade-services/tests/live/bases.rs`.
- The door is `closed::Part::OwnBase`.

**volumes-090**

- `lets_go_of_who_ended`: nobody is let go while they answer the person, and what was written to after its end has the same minute as every other end. "Stop" of the queue still ends an agent at once, its session is over by then.
- `ends_every_agent_of` ends the agent of the queue and those the window opened for the same session; the variants and `prepares` use the one function.
- A copy held by the person is `QueueReason::FolderBusy`, one held by a task is `AfterTask`. No new reason on the wire: an older window says "when the project folder is free".

**road-1**

- **The way in.** `forge::WayIn` is made of a `Lack` (`NoSignIn`, `SignInExpired`, `NoProgram`) where a repository's rules are read. `Cockpit::looks_for_a_way_in` reads them as soon as the shown session has commits to open a PR with, so the foot knows before the press: `Next::Enter(way)`, the line and the command in `Foot::needs`. The browser stays in the "…" menu as `Other::OpenThere`. It asks again after an errand and when the window comes back.
- `Doors::can_install` says whether Homebrew is here; without it "Get gh" opens cli.github.com.
- The rows GitHub, GitLab and Docker in Settings have "Check" from the start. It asks these three programs only and starts no server of the project; opening Settings still asks nobody.
- **"Reading…" that never ended.** `Files::follows` opened the folders over the file in front (`Model::shows`) and laid the rows, but asked nobody to read them: `reads_what_is_wanted` ran only after a press on a folder or after another folder had changed. The row "Reading…" is also what an unread folder looks like, so it stood until somebody folded and opened it.
- **Commits sent nowhere** (`ade_git::commits_sent_nowhere`): `rev-list main --not --remotes`, so what a pushed branch holds is not counted. When a trial merge into `origin/main` changes nothing, the server has it already, squashed. Without `origin/main` nothing is claimed.
- `asks::to_mend` of the automatic repair stays English: `was_sent_to_mend` knows it by its words. So do the requests of `fault/git/asks.rs` other than the merge.
- `Rota::waits_for_new_checks(session, head)`: when a push is seen, the checks of another head are taken down, and an answer of the server with that old head is not believed for a minute. Checks read already for the pushed head stay.
- `Snag::SignIn` on `https://github.com/…` without a key in the address takes `WayIn::on_this_mac` for its button; ssh, GitLab and other servers keep the push in the terminal.
- The demo has the scene `pr-way-in`: a sent branch, nobody signed in, one commit in main that is only here. `pr-green` has the commit too, for the question before the merge.
- `ade_core::stays_here` is the guard of commit subjects, moved from the window: the host names branches by the same rule.
- The config of Usta is out of `GitView::files` only while it is new to git; `GitView::set_aside` names it.

**morning-2**

- `Sharing` (`cockpit/sharing/edits.rs`) knows for every file a session edited whether the change still waits for a commit: it lands when git shows the file clean after a commit, or when it was taken back. After a restart the time of the last commit decides, and only if somebody else changed the file after it. "Mixed", "works here", the message of a commit, the line of a session and Home all ask this one rule.
- `ade_bridge::proof_of_its_work` reads a proof as of the commit that took all of its files along; `latest_proof` is as strict as before and serves worktrees.
- Who made a commit is asked from the commits Usta made and from the git commands the agents ran, also those of before the restart. An unknown maker counts as one's own, as before.
- A branch that is in its base, or whose PR is merged at the very commit that stands in the worktree, is left out of the comparison of worktrees.
- The fifth session of the evening was not cut off by a limit of rows: Usta had ended it, so it went to "earlier". Since it is let go instead (super/morning-1), it stays where it was, and no "1 more" is needed.

**morning-3**

- `Cockpit::evidence_over_the_files` answers for what lies uncommitted in the folder, `evidence_of` answers for the work of the session. The first is silent when the session has handed all in, or when its proof was read as of its commit (`Proof::is_committed`, never written to disk). The second reason covers a session that changes files by commands only: nobody knows its edits one by one.
- An edit that git stopped showing without a commit remembers when it went (`Edit::went_at`). It comes back with the file, unless another session has edited that file since.

**road-2**

- `around::way_to_be_known` decides after a push that GitHub refused over https: nobody signed in leads to the sign-in, a sign-in that git does not ask to `Errand::LetGitAsk`, and both in place to the push in the terminal, because neither window would change anything.
- `ade_git::asks_gh_who_you_are` reads `credential.helper` by the address (`--get-urlmatch`). The errand looks at the same thing from the home folder, so it closes when git asks `gh`, not before.
- `forge/server.rs` names the server of a repository. A domain too long for a button loses its beginning, never its end: the end says whose server it is.
- `Cockpit::way_in_to_a` answers Settings for `github.com` and `gitlab.com` only. A sign-in missing on another GitLab stays in the project that needs it.
- `is_untried` in `ade-acp/src/agents.toml` puts the line into the form; take it off after a live run.
- `without_a_mouse` walks a scene whose board is alive. When the place under the keyboard goes away with a lane that ended, Tab begins anew, and the walk took that for a full round. It now goes on until it finds a new place, and a failure says how many stops there were and how many went away.

**second-walk**

- 2026-12-26. Three more newcomers walked from the first window to the first answer (missing, signed out, ready), without a README. What two of them stumbled over is mended here.

**feature-map**

- 2026-12-26. **A map of what Usta can do** (`.claude/skills/verify-usta/references/features`): 68 areas and the ways that cross them, each told from the side of a person: what it does, how to get there, how the driver plays it, what goes wrong. The form is the feature map of Lauren Tan (pstack, `create-verification-skill`): a list in `README.md`, one file for an area, four headings, no insides of the code. It belongs to a small skill, `verify-usta`, that says how the driver of Usta is started. Nobody calls the skill by itself (`disable-model-invocation`), so it costs a session nothing until somebody asks for it.
- `references/sources.md` stands apart from the map: 438 sub-features with the version that brought them, the test that holds them and the folders to read. Two have no test: `Run now` of a schedule, and the words about what else was done since a message.
- `ade-core/tests/all/feature_map.rs` compares the map with the code: the list and its files, the headings, every test, folder, id, scene and script that is named, and the doors with `closed.rs`. On its first day it told that five doors had been opened under the map. It knows nothing of the sentences: whether they are true only a run of the driver can say.
- The recipes that name a file of `scripts/shots` were played when those scripts were made. The other steps were written from the code and the tests and have not been played yet.
- `CLAUDE.md` has the rule: a change of what a person can do changes its file of the map in the same commit.
- Found on the way: seven usual keys were not in `docs/KEYS.md` and stand there now (`⌘⇧H`, `⌘O`, `⌘⇧V`, `⌘L`, `⌘⇧M`, `⌘⇧I`, `⌃Space`). Still open: `HandoffPacket` in `ade-core` is stored and carried, but only tests ever make one. The editor has no item in the menu bar, and `Past versions of the file` and `Format this language on save` are only in the palette.

**doors**

- `closed::SHUT_IN_A_RELEASE` names what a release holds back, and it is empty since 0.10.0. To shut a part again, put it there: its actions, marks, samples and scenes go with it (`Part::behind`). Other agents need the host, so `USTA_HOST=0` still takes them away.

### 0.11.0: the line of work, and nothing lost on the way (2026-12-26)

**line-of-work**

- **What a line knows** is `ade_core::LineOfWork`: requests, edits, checks, commits and returns, in any order and as often as they come. `Store::line_of(session)` reads them in one go. An edit is read from its line in the feed, its packed details are never opened; those of checks, returns and git commands are.
- A request is judged by the `Proof` that is kept for it (`ade_bridge::proofs_of`, the last twenty of a session), else by the checks of the project that Usta saw (`Proof::of_a_request`). A check that the agent ran itself is known from a kept proof only: an older request then has the ring, and its hint does not say "not checked".
- The last sign is `evidence::Checked`, the word of the bar and of the lists, held by `workline::the_last_sign_is_the_word_of_the_state`.
- A return puts out what was asked after its point, a return that is undone lights it again (`line_of_work/undone.rs`). A point belongs to the message within 15 s of it, as in `cockpit/back.rs`.
- `workline::WorkLine` stands in the shell above the chat, not in it: pointing at the line draws the line and leaves the kept chat alone (`workline::pointing_at_the_line_does_not_draw_the_chat`). Its stop for the keyboard and the screen reader is in the chat, so that Tab comes to it between the head and the feed.
- The hour of a commit made with the button comes from git by its hash (`ade_git::commits_named`).
- **The price** with the door open, run 51930394514: a chat costs +1.8 % of the instructions and Home +0.4 %, under the 5 % that were set. The measurements without a line were taken out with the shut door, the ones with it stay.
- **Looked at** in pictures of the demo: 1440, 1000 and 880, black and light, ru and en: at work, a red check, a commit, a return, a day of twelve requests, the hint, home, the morning, and a film of leading. Mended after the first look: a second rule under the head while the chat is scrolled, the name too near to the line, a commit that read as a sign of its own, the hint that lay on the request it had led to. The quieter commit of an undone request came after the last pictures.
- What is read from the disk does not take the lines of an edit that was heard live (`line_of_work/happened.rs`).
- **Edits of a request** in the demo come from the edits of its own feed (`stage/git.rs`): the demo has no git points. A real git holds them in `workline::the_edits_of_one_request_stand_beside_the_chat`.
- **A chat that asks in words and rests** waits for you on the line, as the line over the message box and Home say (`Cockpit::asks_at_rest`).
- **Left:** VoiceOver by ear, and a person who speaks Kazakh has not read `words/kk/line.toml`.

**saves**

- Which commit took the work is read from git and the proof, so it survives a restart (`newest_of_the_work` in `cockpit/commits.rs`): from the oldest to the newest, a commit counts when it takes a file of the proof that no earlier one took, when it was there before the proof ended, or when the session is known as its maker. `GitView::earlier` keeps the commits behind the one that is shown where there is no server and no base.
- A commit from the panel is written down as made by the session only when the session had something to commit (`Cockpit::has_work_to_commit`).
- `finish_merging` stages again what belongs to the merge and was written later: files that were settled and files the merge brought. Files of nobody's merge stay out.
- The losses are lines that stand on one side and nowhere on the other, empty ones left out (`editor/losing.rs`). They are weighed once per change of the text.
- Scenes `saves`, `saves-pr`, `parted` and `parted-here` lay a real git project into the temporary folder (`stage/table.rs`); `asks` ends with a question. A script may begin with `# first <name>`: that script runs first in the same folder, so the picture is taken after a restart.
- The rule of "Asks you" was held against 190 answers of our own runs: none was taken for a question by mistake. All of them are runs without a person, and none ended with a question at all.

**commit-with-unsaved-text**

- `Cockpit::to_save_in` holds the unsaved files of a folder together with the `GitView` the person had before the eyes at the press. The files go through the usual save of the editor (`editor/page/saving.rs`). A refusal or a dispute opens the file with its reason, and nothing is committed. `git_act_on_saved` then replaces only the saved files in that view, so a change an agent makes in the meantime is still left out of the commit. A file that was staged whole, or settled in the merge, is staged again.
- A file belongs to the deepest git root that holds it, so a worktree inside a project does not count as the project.
- `Store::last_edits` gives the last edit of every file by session. `Cockpit::learns_the_edits` asks it once for each session of a shared folder, when git has been read there. Before that only the history of an opened session told of its edits.
- The folder of a session whose agent was let go is followed by git like any other.

**second-day**

- Whether an answer asks is read from the text, without a model (`signal/question.rs`): the last text of the turn ends with a question mark, quotes, brackets and marks of Markdown may follow it, and it stands outside of code and of a quotation. The question must be the last thing of the turn: work done after it asks nobody.
- After edits whose checks passed the word stays "Ready": "Done. Anything else?" is courtesy. After edits nobody checked the question wins, for there "Finished, not checked" says less than "Asks you". What this may get wrong: a project without checks and an agent that always ends with a courteous question.
- It is amber and stands among those that wait, for a person has to answer. It makes no sound of its own: the end of the turn was told already, and nobody is held up by a card.
- The tree follows what is shown (`Cockpit::root_of_the_files`): a session or its variants show the copy, the code shows the folder that holds the file in front, every other page shows the project. The marks of git in the tree are those of the folder shown, no longer those of the last session.
- What was merged is brought in by a step forward only (`ade_git::take_in`, `merge --ff-only`): the folder must stand on the base branch, with nothing loose and no commits of its own. Whether it lags is asked of the server once for a merged pull request of the session that is shown, in the background. The button stands in the chat, for the road and the panel belong to others in this train.

**home-and-the-day**

- The cockpit waits up to 3 s for the proof of a turn that edited or ran something (`cockpit/settling.rs`); the bridge takes 400 ms plus the time of git.
- A copy of an idle session is never handed over: its agent may still sit in that folder. The pool gets one more place instead, up to four of them.

**hints-and-pictures**

- B-13: `scripts/feature.sh <name or number>` takes one picture of one feature of the map, from `scripts/shots/map/`. The code features stand on a throwaway project made by `scripts/shots/ground/shop.sh` and opened through `USTA_DRIVER_FOLDER`; no new demo scene was needed. Six features have no picture and say why after `No picture:`.
- B-11 and B-14: the hints, the menu item, past versions in the menu of a file and form on save in Settings are in.
- B-11a: `ade_core::wish::fetched` reads the package name from npm, pnpm, yarn, bun, npx, pip, uv, pipx, cargo, go, brew, gem, bundle and pod commands; a command it does not surely read gets no line.

**as-a-person**

- Every release is walked the way a person starts it: `scripts/as-a-person.py` opens the app with its host, gives it a home of its own and pretended `claude`, `gh`, `docker`, `ssh`, `npm` and `pyright-langserver`, lets the pretended agent open the page of the project through the tools of Usta, and waits for each answer in the window. An answer that does not come is printed as `SILENT` with what the window says instead, and the walk is red. It refuses to walk at all when the host does not run: without it the window falls back to its own terminals and everything answers, which is how Docker, the servers and GitHub stayed silent from 0.7.0 to 0.9.0 with green checks.
- `person.yml` runs it on branches `person/**`, by hand, and on a tag: `dmg.yml` and `finish.sh` publish nothing on a commit without a green walk.
- What the walk found on its first day: where the login keychain does not open, `Page.navigate` never answered and the page stayed white. `Services` is in the palette only after Preview was open once, because `look_for_services` looks for a compose file only then.
- `scripts/update-trial.py` still opens Usta without its host: only `ade-ui` lies in its bundle.

**What the reviews changed**

- Two independent reviews read the whole of 0.11.0: one major finding (`take_in` replaced an ignored file of the person) and six medium ones, all repaired with a red test before; the second look found none that is major.
- `take_in` asks `hidden::refuse_early` as the two merges do, and its own merge runs with `--no-overwrite-ignore`: git honours that key for a fast-forward, so a file that appears after the look is refused too. A three-way merge ignores the key: `join` holds the places with `Reserved`, `merge_here` has only the look before it.
- The last sign of the line comes from `signal::Around`, the same facts as the word of the sidebar and of Home (`signal/checked.rs`), and `workline::the_last_sign_is_the_word_of_the_state` holds it against the word that is drawn, in 17 states. The status bar at the bottom speaks of the session: after a question it may still say what the last work came to.
- An install is explained only when every word of the command is on a list (`wish/fetched.rs`): the flags of each program, `echo`, `head`, `tail` and a `cd` inward beside it. Everything else leaves the card without that sentence.
- `scripts/publish.sh` wants a walk of the commit: a green `person` run or `target/walked/<commit>.txt`, which `scripts/as-a-person.py` writes on a clean tree. `green.sh`, `walked.sh` and `release/finish.sh` count only runs of a push or of a hand, never of a pull request.
- What a refused update left beside the app is removed while its lock is still held: a program started in that moment kept a copy of the lock, and the folder stayed.

### 0.12.0: a window of glass, motion that says what changed, debts closed (2026-12-28)

What each branch of this release decided, measured and left, as its notes said it. "This branch" is the one named in the heading above the line.

**The glass window** (`super/glass`)

*How it is built*

- **The wash is laid by a third route, neither A nor B of the spec.** The root of a window (`gpui_kit::base::Root`) is `Styled`, and its own style is refined over what the kit's plugin sets (`gpui-base-1.0.0/src/root.rs`: `content.refine_style(&self.style)` after the plugins). So `desk::keep` makes the root transparent once, and the shell paints the wash or the field itself. The theme of the kit is untouched: `theme.background` stays the opaque page, so every kit component that paints it (`Dialog`, `Sheet`, `Kbd`, `Separator`, tabs, the toggle) stays opaque, and so do the 58 knock-outs. Route A would have made the dialog of the palette translucent (`dialog.rs:839` paints `tokens.background`), route B would have moved 58 call sites.
- **`desk.rs` knows what is behind the window**: `Behind::{Nothing, Blurred, Shown(StandIn)}`, the stop of the setting and the two settings of macOS. A test window has nothing behind it and is opaque. A driven run paints a stand-in desk under the wash (`USTA_DESK=white|black|picture`, `picture` by default) and keeps the window opaque, so a picture is the same every time. Only a real run asks macOS for the blur (`WindowBackgroundAppearance::Blurred`), and switches it while it runs (`Window::set_background_appearance`) when the setting, Reduce transparency or full screen changes.
- **Reduce transparency and Increase contrast** are read from `NSWorkspace` through `objc2-app-kit` (feature `NSAccessibility`): two safe calls, no `unsafe`. They are read when Usta starts and each time its window comes to the front again, not by a notification: a person changes them in System Settings, which is another window. A change made while Usta stays in front is seen at the next activation.
- **The glass of a look** is the table `[glass]`: `window`, `clear`, `field`, `chrome`, `card`, `pane`, `overlay`, `hair`, `shadow`. `black.toml` and `light.toml` write theirs; the other four looks and a theme of one's own get theirs by one rule from their ground (`look/material.rs`), and a theme may write any of the nine itself.
- **One helper draws an island**: `surface::island(Material)` (fill, hairline, radius 14; a shadow under `Material::Overlay` alone) and `surface::rimmed`, the same for a column, where the hairline lies over the content and takes no room.
- **A column keeps its width and gives its island the gaps.** `fit()` and the widths a person chose are untouched, so `tests/all/frame.rs` holds as it was. The island of a column at the side of the window is 12 narrower than the column (8 to the edge, 4 to the gap), 10 under 1000. Restated for that: `fold.rs` (panel 468 of 480; chat and panel at least 430 at 880, before 439 and 430), `look.rs` (heads at 8, not 0), `first_run.rs`, `commits_floor.rs`, `changes_files.rs`, `two_sessions.rs`, `two_sessions_hands.rs`, `team_view/stage.rs`. `kit.rs` scrolls to its Save button: the page is 16 shorter and the button stood half under its end.
- **The islands follow the motion of PR 60.** While a column opens its island grows with it and the island of the middle gives way, the gap between them growing from 0 to 8. While a column closes, its strip is still the opaque page over the middle, as before: islands in motion are their own step.

*What this step does and does not do for "all one tone"*

It changes the silhouette of the window and brings a second tone: the field of the window and the sidebar take the tone of the desktop. What is read, the chat and the panel at 96 and 97 %, is dense on purpose and does not look like glass. Over a dark desktop in the dark look, and over a white one in the light look, an island is told from the field by its hairline alone. The lighter glass of session cards and of the strip comes with slices 2 to 5.

*Plates on the lightest glass*

- The sidebar was built for an opaque page: its plates were opaque greys (`ground.hover` `#1a1a1a` on `#050505`). On a sheet of 78 % that takes the tone of the desktop they vanished over a middle desktop and stood darker than the sheet over a bright one. They are translucent now: `glass.plate` under the pointer, `glass.plate_lit` under what is chosen, `glass.plate_down` under the press (`surface::Plates::of_chrome`, `surface::chrome_row`). Used by the rows of the sidebar, the plate that glides under the chosen session, the tree of commits, the tree of files and the cells of the status bar.
- **How strong a plate is** (`look::material::a_plate_parts_from_the_sheet_it_lies_on_over_any_desk`, over a white, a black and both colours of the picture desk, both stops, with and without more contrast, and without glass): the chosen plate stands between 1.3 and 1.45 from its sheet, 1.3 being the hairline's threshold (a plate says where the choice is as the hairline says where the island is) and 1.45 the cap, because the owner asked for less light and a plate is the lightest fill of a dark window; the plate under the pointer at least 1.12 and weaker than the chosen one; the pressed one stronger than the chosen. In the black look: 1.15 to 1.21 under the pointer, 1.31 to 1.39 chosen, 1.44 to 1.53 pressed; in the light one 1.17, 1.34, 1.43. On `beta` the chosen plate stood 1.17 from the page. The first try of this branch was 1.5 to 1.7 and was taken back: too bright, and the words on it fell to 3.2.
- **The inks are held on the plates too** (`every_ink_reads_on_every_island_over_a_white_and_over_a_black_desktop`): the sheets with a plate over them are surfaces of `pairs::lifted` like the sheets themselves, over the same four desks. Text, soft and quiet text read at 4.5 on every plate (7 in the contrast look and under Increase contrast); a coloured mark (the accent, the sign of an agent, amber, red, green) at 3; the two palest inks not lower than on the page. **Idle text departs from what was asked**: it reads at 4.5 on a sheet and under the pointer and at 3 on a chosen or pressed plate, not "as on the page". Its ratio on the page (5.1 in the black look) is above the 4.5 of quiet text, so holding it on a plate would make the paler ink the brighter one; a row that is chosen switches to the lit ink anyway (`fill::idle_lit`). After the lift the scale keeps the order each look had as read (`the_inks_keep_their_order_on_glass`). In the black look on glass: quiet `#9b9b9b` to `#aeaeae`, idle `#7f7f7f` to `#9b9b9b`, at rest `#5f5f5f` to `#929292`, off `#5a5a5a` to `#8b8b8b`; in the light one quiet `#5d5d5d` to `#515151`, amber `#c07200` to `#a45800`. The scale is closer together on glass than on the page: that is the price of reading over any desktop.
- What must hide the words under it (the three dots of a row, the age of a commit, a row in flight, the head of the floor while it opens) cannot be translucent. It is painted in the sheet's own colour made solid, with the plate over it (`Glass::solid`, `Glass::beneath`). Over a bright desktop that chip is a little darker than the row around it.
- The fade of the list above the floor and the two fades of the commit tree were gradients into the colour of the page, a black band on glass. They are hairlines now (`commits::cut_below`, `cut_above`). The lines of the floor are `glass.hair` too: `theme.border` is not seen on this sheet.
- Not done: buttons of the kit on the sidebar ("Find the folder…") are still opaque greys.

*Where the spec was wrong or was not followed*

- Routes A and B: see above, a third one was there.
- `glass.pane` is 96 % in the dark look and 97 % in the light one, not 94 and 95, and its colour is the page (`#050505`, `#fcfcfc`), not `#0a0a0b` and white. Reason: the knock-outs. 58 places paint the opaque page over a pane (the foot of the chat, sticky heads, the strips of Preview). Over a white desktop a pane of 94 % stands 11 levels above them and every one shows as a darker band; at 96 % it is under 4.
- `glass.hair` is 13 % white and 19 % black, not 9 and 10. The test of the spec (the hairline 1.3 from the field) failed at 9 % over a black desktop in the dark look (1.22) and at 10 % over a white one in the light look (1.16). The rule of the spec was followed: the hairline was raised, no shadow came back.
- The quiet inks got no second set of values "on glass". An ink that does not read on a sheet of glass is moved by the rule that already mends a theme of one's own (`look/pairs.rs`), when the look is worn and only while glass shows through. In the black look that moves `ink.idle`, `line.field` and `code.comment` a little; without glass, and in a full screen, no ink moves (`look/material/tests.rs`, `without_glass_no_ink_moves…`; `islands::a_full_screen_is_opaque_and_wears_the_inks_it_has_without_glass`).
- **The third ink does not read at 4.5 on glass, against the spec.** `ink.off` (a word that is off) and `ink.at_rest` are under 4.5 on `beta` too: 2.96 and 3.19 on the page in the black look, because what is off is meant to be quieter. Their threshold on glass is named in the test: not lower than each has on the page of its look without glass. Without the rule they fell to 2.22 and 2.40 on the sidebar over a white desktop.
- The spec asks to observe `NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification`. It is not observed: the two settings are read anew when the window comes to the front, which needs no block and no `unsafe`. The feature `NSAccessibility` of `objc2-app-kit` was already switched on by the kit's own use of the crate and is now named in `Cargo.toml`.

*Decisions taken alone*

- The driven run stands on the `picture` desk when nothing is said, because a person sees glass by default.
- The opaque variant paints a plain field (`#060607`, `#ececef`) and no coloured spots: the owner asked for no glow.
- A row in flight, a closing sidebar and the head of the floor while it opens are painted in the sheet's own colour made solid, not in `glass.overlay`.
- The status bar and the strip of the demo stay edge to edge, as strips of `glass.chrome` with a hairline above. As a floating island the bar would take 12 more of the height and change what fits into it.
- The panel in a window of its own, the window that refuses a second Usta and the title bar of the gallery are not glass yet.
- `Since` of `look-glass` in the feature map is `0.12.0`.

*Measured*

- At rest a glass window asks for no frames: `islands::a_glass_window_at_rest_asks_for_no_frames` (120 ticks, 0 frames), and `perf idle::a_glass_window_asks_for_no_more_frames_than_an_opaque_one` beside the opaque one. Numbers of the run are in the pull request.
- **Not measured: the cost of the blur in the window server**, in frames and in energy. It needs a real window in front of a moving desktop, and an agent opens none. It is Б-42 of the backlog (issue #130), with the way to measure it by hand and what follows from the numbers.

*Known*

- A knock-out inside a pane (the foot of the chat, sticky heads, the strips of Preview) is 3 to 4 levels darker than the sheet around it over a bright desktop in the dark look, at the stop the app comes with, and as much lighter over a dark one in the light look. The knock-outs are opaque because they cover what scrolls under them; so a pane cannot be made more transparent while sticky heads and the foot of the chat lie over the scroll and not beside it. For the next slice: lay those parts beside the scroll, then the pane can go to the 94 % of the spec.
- A closing column is a strip of its sheet's solid colour inside the middle island for its 360 ms, not an island that shrinks.
- `ground.scrim`, the inset and the session colours of the spec are not in `[glass]` yet: nothing draws them before slices 2 and 4.

*Words for a reader of Kazakh (Б-12)*

`settings`: `glass` «Шыны», `desktop_through_the_window` «Жұмыс үстелі терезе арқылы қаншалықты көрінеді», `glass_clear` «Мөлдір», `glass_tinted` «Күңгірт», `glass_off` «Өшірулі».

**A colour and a sign for every session, a warm sheet under what waits** (`super/glass-sessions`)

The second step of the look «Острова»: every living session has a sign in a colour of its own, states that are said in a word lie in flat pills, and what waits for the person lies on an even warm sheet. The layout is the one of the first step. After this step the window is still dark with coloured marks on it; more colour comes with the session cards of Home.

The first try of this branch laid a blurred amber light under what waits. The owner saw it and said: «что за желтое пятно не очень смотриться». The light is gone: no shape, no middle, no gradient, anywhere.

*How it is built*

- **The warm sheet** is `glass.card_lit`: the colour of a card with amber mixed in, 8 % in the dark looks and 12 % in the light ones, as dense as `glass.card`. `surface::beneath_what_waits(id, round, lined, cx)` is one element with one fill, the first child of its island; without glass it is `glass.card`, with an amber hairline where `lined`. Rows on it (the options of a question on Home, its command) lie on `glass.plate` (`surface::insets_of_what_waits`); what must hide text on it takes `surface::ground_of_what_waits`.
- **How warm** (measured by the reviewer of the first try, CIE76, the sheet against the pane it lies on, worst desk): Black 9.0, Light 7.6; the light it replaces stood at 27. The test holds 6 at least over a white, a black and both colours of the picture desk, in six looks and both stops, and that it stays a tint (the nearest pair under 15).
- **What waits moves no ink.** The first try moved the text inks of the whole window so that they read on the lit sheet; in Black `quiet` became `#c5c5c5` beside `soft` `#c8c8c8`. Now `quiet` is `#aeaeae` again, as after the first step, and the test says so. Quiet text reads at 4.5 on the sheet and on a row of it, at 3 on a row under the pointer or the press.
- **The levels of text.** `text`, `soft` and `quiet` stand 5.0 apart at least (CIE76) on the stop `Tinted` in every look (the nearest: High contrast 5.2, Graphite 5.3). On the stop `Clear` they come closer since the first step: High contrast 1.7, Graphite 2.4, Dala 3.9. That is not of this branch and is not held by a test.
- **The colour of a sign is the colour as written.** The first try moved the six inks until the word `Working` read at 4.5 in a pill on the heaviest sheet, and the sign wore the same ink: on glass the nearest two colours came from 17.0 apart to 10.7 (Graphite 8.5, High contrast 7.2). Now the sign takes `sessions.inks` as they are in every look and on every desk (it needs 3 and has it), and the word of the pill has an ink of its own, `Look::session_words`, moved along the hue until it reads on the fill, which keeps the colour of the sign. The four dark looks share one palette and the two light ones another. The test holds: the six inks on glass are the written ones, and the nearest two stand 15 apart at least (dark 17.0, light 26.4).
- **A sign is kept with its session.** `TaskSession::sign: Option<Worn>` (`ink`, `dots`), a mark like the given title: `keep_marks` carries it, and the first one stays. `Worn::handed_out(living)` gives the colour and the dots that were taken longest ago among the sessions that live, free ones first, each counted by itself, so living sessions differ in both while there are enough. The cockpit hands it out when it hears of a session it does not know, that has no sign and lives (`Worn::is_owed_to`), before the event reaches its state (`cockpit/worn.rs`), and asks the store to keep it (`StoreAsk::Marks`, off the main thread as every mark). A session that comes back from the store is told to the window with the sign it has or the one of its id (`Worn::as_it_was_kept`, in the three places where stored sessions enter the window), so an old row is never given a new colour. Views ask `session_sign::dots_of(id, cx)`, which knows what the cockpit heard and falls back to the id.
- **Where it is kept.** In a table of its own, `session_signs (id, ink, dots)`, made by the first write with `CREATE TABLE IF NOT EXISTS`, outside the numbered steps of the schema. A column would have been a step, and 0.11.0 refuses a file with a newer step (`SchemaTooNew`). So the rows of `sessions` and the number of the schema are what they were: `ade-core` `worn::the_sign_is_kept_beside_the_sessions_and_the_version_before_reads_them_as_it_did` reads the file with the `SELECT` of 0.11.0 and finds the schema at 22. As JSON a session says `sign` only when it has one, and a reader that does not know the field reads the rest. The next numbered step of the schema must reckon with it: the table may be there already, so that step makes it with `IF NOT EXISTS` too, or leaves it alone.
- **The line of work** takes `session_sign::ink_of(session)` for the step under way (`workline/paint.rs`, `under_way`); `Drawn` knows its session.

*Where the spec was wrong or was not followed*

- **The sixth colour of the spec, sand `#e3c680`, is amber**: 3.6° from `state.waits`. It is orchid now, `#e3a0f7` and `#7a2591`.
- **The light of the spec is gone** on the owner's word: `glass.lamp`, the lamp tokens and the lit variant of the sheets left with it. `glass.card_lit` is no thinner glass any more but the warm card.
- **The colour does not come from a hash** as the spec said, but is handed out and kept; the hash is what an old row wears.
- **The dots run only in the head of the open session**: one working agent wakes one view a step (`one_tick::`, PR 60), and the head is in the view that is awake anyway.
- **Pills on Home rows** under the headings `Working` and `Ready` come with the cards of the next step.

*Decisions taken alone*

- A table instead of a column, see above.
- "Begins" is: heard by the window for the first time, with no sign, and alive. What has ended takes no colour from the living and wears what its id gives. The demo begins its sessions in one order, so each has the same colour at every start.
- The sign is handed out by the window, not by the host: the window is what knows every session of the screen. Two windows that begin sessions at the same instant could give the same colour; the first one kept wins.
- Without glass only the open question on Home has the amber line; in a session the card has it.
- The accent of the app is no longer in a row of Home (`home::tests::still`, the fact `the accent` is redrawn but not seen).
- `Since` of `look-sessions`, `look-pills` and `look-warm` in the feature map is `0.12.0`.

*Known*

- Sessions from before this version, and more than six living ones, can share a colour.
- The answered question that folds away on Home has no sheet under it while it folds.
- On the stop `Clear` of the glass `soft` and `quiet` nearly meet in three dark looks (High contrast 1.8, Graphite 2.5, Dala 3.9; Black 6.2). That is of the first step, not of this branch.
- When the sign cannot be written, the person sees a message about a change to a session, an act they did not do.
- Archiving a session and removing a project leave the rows of their signs; deleting a session takes its row.
- Sessions from 0.11.0, and sessions the queue begins at night with no window open, wear the sign of their id and may look like a neighbour.
- A colour can change before the person's eyes only if the request to keep it did not arrive: then the next start gives the sign of the id.
- That a sign reaches the store from the window is held by `kept_sign::a_sign_that_was_handed_out_is_the_same_after_a_restart`, with the window's own store, not through a host.
- Not seen by anybody: the real blurred window.

*Words for a reader of Kazakh (Б-12)*

`home`: `waits` «Күтуде», `waits_for` «{age} күтуде».

**Motion** (`super/motion`)

*What moved before this branch, and what did not*

Read from the code on `beta` at `c3f15efea`.

| What | Before | Curve and length |
| - | - | - |
| A new entry of the chat | its room opens, its ink follows; three at once at most, more are simply there | spring `SPRING` 20.9 over `OPENS` 430 ms; ink after `WORDS_WAIT` 90 over `WORDS_COME` 170 |
| A reply | pours word by word | `WORDS` 420, `WORD_STEP` 28 |
| A card that asks | its room opens like an entry, its answers light up while it rests | `OPENS`; `REST` 300 |
| An answered card | folds to one line, the answer comes at 50 ms over 120 | `LEAVES` 360, `SPRING_LEAVES` 24.9 |
| A row that changes its group in the list | travels, the others part; farther than five rows it goes out and comes up | `OPENS`; `WORDS_GO` 60, `WORDS_COME` 170 |
| A row that changes its section on Home | the old room closes empty, the row opens anew in the other section | `LEAVES`, `OPENS` |
| The line under the tabs | glides to the chosen word, turns round where it is | `OPENS` |
| The body of the side panel after another tab | fades in from 4 px below; a second click starts it over from nothing | cubic ease-out over `WORDS_COME` |
| The pointer over a row | the fill fades in and out; a turn half way jumps to the other end first | cubic ease-out over `FAST` 120 |
| The command palette | the kit's default: slides down from the top edge of the window with the scrim, the same backwards | 250 ms, the kit's own bezier, no token of Usta |
| The agent at work | light runs through the words, the eagle shows the kind of work | `LIGHT` 1.8 s, `MARK` 2.4 s on the one tick `STEP` 40 |
| A sign that turns to "needs you" | a ring closes into a dot | ease-out over `TURN` 240 |
| Counts of steps and lines | digits roll | `DIGIT_TURNS` 200, `DIGIT_STEP` 30 |

Where a state changed with no motion though the eye follows it:

- the words "what the agent does now" in the list, on Home, in the line under the chat, in the line of a team, in the row of a helper and in the palette: cut in one frame;
- the step beside the clock under the chat, and the clock itself;
- a row under the pointer has no answer to the press at all, only to the pointer;
- a sign that turns from working to ready, stopped or failed;
- a row that gains or loses its second line (its height);
- a card between the click and the answer of the agent;
- the body of the panel that leaves when another tab is chosen.

*What this branch decided*

- **The words of now: only the end that changed moves.** The first cut of this branch crossed the old and the new line for five frames. The review showed what that looks like: words with a common beginning ("Claude is waiting for…", "Reading …") stood doubled, 4 px apart, and the first frame under the chat read "Claude is waiting for Builder 1", which the agent never said. The lead decided the rule that stands now. `motion::stem` finds what both lines begin with, by whole words, so "Builder 1" to "Builder 2" moves a digit and "Reading a.rs" to "Running tests" cuts no word. That beginning is drawn at its place in every frame. The old end leaves over `NOW_GOES` 90 ms, fading and rising 4 px; only when it is gone does the new end come from 4 px below over `NOW_COMES` 200 ms on the cubic ease-out, 290 ms in all. An end that is not there takes no time.
- **Every frame is cut from one real line.** A frame draws the whole old line or the whole new line, laid out as it stands at rest, twice: once with only the beginning seen, once, 4 px higher or lower, with only the end seen. What is not seen is faded to nothing by the text itself (`HighlightStyle::fade_out`; a colour without ink would be blended away and show the text). So no letter is laid out anew, nothing is truncated differently than at rest, and no frame holds a word of the other line. Which letters a copy hides is decided in one place, `motion::unseen`, and both ways to draw a line go through it as a `motion::Part`: the plain one (`part_of`) and the one with the light under the chat (`craft::shimmer_of`). `Part::seen` says which letters a copy shows, and `motion::part::tests` hold that the copy with the beginning and the copy with the end show one line between them, once: for a common beginning, for none, for a line that is all beginning, for Cyrillic, quotation marks, an emoji of several signs and a line without spaces before its first space. Before this, the review showed, both copies could draw the whole line and no test noticed. A line as wide as its words (under the chat) is as wide as the old line while its end leaves and as wide as the new one afterwards: the clock and the step behind it move once, in the frame where no end is seen.
- **Only what could be read moves.** Words that stood for less than `NOW_STOOD` 400 ms are replaced at once, and a change half way goes on from where it is with the newest words. A burst of reads therefore costs no frame of its own. Reduce motion switched on half way ends the turn in that frame (the remark of the review bot).
- **GPUI has no blur for content.** The bookmarks show this line changing through a blur. Nothing is imitated.
- **Under the chat it rides the one tick.** The line there already draws 25 times a second for its light; the turn asks for no frame of its own (`on_the_beat`), so ten agents still draw no more than one (`one_tick`, red at 63 wakeups in two seconds before this). In the list and on Home nothing else moves, so the turn asks for its own frames: at most 290 ms of them after a change that waited 400.
- **A tab of the panel.** `panel/turn.rs` replaces the rise from below. The body fades in over `WORDS_COME` 170 ms on the cubic ease-out while it travels `space::S2` 8 px from the side of its word. A change half way keeps the share it had reached (`began_at`), so opacity never falls back to nothing; only the side turns. What a person does a hundred times a day from the keyboard does not move: `window.last_input_was_keyboard()` at the moment the tab changes. The body that leaves is still cut in its frame: keeping two bodies of the panel alive for a cross-fade would draw both (a diff and a terminal) for 170 ms.
- **A press.** GPUI cannot scale an element, so a press is a ground: `fill::pressed`, the one the tabs and the buttons already use, with no fade, because the answer to a press must not be late. `surface::pointed_row` and the row of a commit take the kit's `.active`. A row of Home cannot: its inner row keeps the focus for the keyboard by `prevent_default` on every press, and GPUI then never marks the outer frame as pressed (seen red in `pressed::a_row_of_home_answers_a_press_in_its_frame`); `motion::pressing` holds it instead. The review found three faults in the first cut of that, all mended: the release was heard in the bubble phase, where the inner row stops it, so a line that stays on Home after its click ("N projects", "N more", a collision) stayed pressed until the next click anywhere; the frame lit for any press inside it, so a row that opens nothing and a press on `Review` or `New session` lit the whole row. Now the press is set by what answers the click: `Keys::walkable` sets it for its line, and only when nobody inside has taken the press already (a button of the kit prevents the default before the row hears it). It is let go by any release of the left button, heard in the capture phase on the line and outside it. A row that is removed while pressed drops its state with it; one that changes its place keeps its id and is let go like any other. Not mended: the 8 px of a line's frame outside its inner row open the session on a click and show no press. The plate under the three dots of a session follows the press of its row (`group_active`), or it would stand out as a dark square.
- **The pointer.** `motion/hover.rs`: the fill keeps the share it had reached when the pointer turns (`Hover::from`). Before, leaving at a third of the way showed the whole fill for a frame and then faded, and coming back fell to nothing first. Length and curve are as they were, `FAST` 120 ms on the cubic ease-out: in its first frame, 16 ms after the pointer came, a third of the fill is there.
- Buttons were not changed: the kit switches their hover and pressed grounds in one frame, which is under 100 ms already, and the rule "buttons never move" stands until a look is chosen. The 29 rows that take a plain `.hover` of the kit (files, the team, the board, slash commands) have no pressed ground yet.
- **The palette.** It was the kit's default entrance, 250 ms from the top edge with a curve of the kit, both ways, also after `cmd-k`. What is called from the keyboard a hundred times a day must not move, so the entrance is chosen in every frame by the last input (`comes_as` in `command_palette/mod.rs`): a key gives `DialogEntrance::None`, the pointer `FadeSlide`, which takes `theme.motion.duration_normal` (`BASE` 160 ms), the kit's `easing_enter` and its short distance of 4 px. Because the kit asks the builder each frame, a palette opened with the pointer and closed with `Enter` is gone at once, and typing while it still comes completes it. The six other dialogs without an entrance of their own (the large picture, the large drawing, the errands) keep the kit's slide: not part of this task.
- **A turn that ends.** The row already travelled to its group in the list (spring, `OPENS`), and its words now turn softly (above). What was missing was the sign. `signal/closing.rs` knew one turn, to "needs you" (a ring that closes); it now knows a second, to `Ready`: the tick comes over the same `TURN` 240 ms on the cubic ease-out, its ink from nothing and its size from `SIGN_COMES_FROM` 0.6, never from a point. An icon of the kit is an SVG, the one kind of element GPUI can scale, so this is as is. Only a turn that ended in sight gets it: the flag of each place keeps what it last drew for as long as it is drawn (`InSight`, a state of the element), so a row that was hidden, scrolled out of a lazy list or on a page that was not shown finds its session ready and plays nothing. The first cut asked a table of the whole app instead and played the tick at the first glance, ten seconds late. The ring of "needs you" keeps that table: it was so before this branch. A shell keeps its own sign, and `Answered`, `Stopped` and `Failed` are still cut. On Home the row still leaves its section empty and opens anew under `Ready`: the place of a row there includes its section, and letting it travel is a change of `home/sections.rs` and `flow.rs` that did not fit this night.
- **A new entry of the chat and a card that asks or is answered were left as they are.** Both already move by the rules of this repository: the room opens by the spring, the ink follows, an answer folds to one line without moving the text above, and `arriving.rs`, `still_text.rs` and `cards_meant.rs` hold that frame by frame. The one gap found there, a card between the click and the answer of the agent, is a state without motion and not a motion that is wrong.
- Not done here: the line of a team, the row of a helper and the palette still cut their words. The first frame of the tick is an empty place: the dots are cut and the tick has no ink yet.

*Cost of a frame*

- The words of now: for 290 ms the line is shaped and painted twice instead of once (and a third time, unseen, while the old end leaves, so that tests read the new words at once), and one row (Home, a cached view) or the list of sessions is drawn again each frame. At rest the line is one wrapper deeper than before and asks for nothing.
- A tab of the panel: the whole panel is drawn again for at most eleven frames after a click, as before; nothing is added to a frame. Before, a second click asked for eleven more from the start.
- A press: the window is drawn once on the press and once on the release, which the kit does for every pressed style. The fill under the pointer costs what it did.
- The palette: nothing for a key; for the pointer the window is drawn for about ten frames, fewer than the fifteen of the slide.
- The tick: one icon is drawn again for fifteen frames in the row that owns it, once per turn.
- Measured, debug build, `tests/perf` `idle::` (the two that count frames): a window at rest asks for 0 frames in two seconds on Home and in a chat; with one agent at work 50 wake-ups in two seconds, the one tick, as before this branch. The timed budgets of `tests/perf` were not run: they need a release build, which this night's disk had no room for.

**Debts of git** (`super/debts-git`)

- `HandoffPacket` and `GateResult` are gone from `ade-core`, with `BusEvent::Handoff` and the three methods of the store. Only tests ever made one. The table `handoff_packets` stays in every database and is still emptied with its session: an older Usta that comes back after a bad update deletes from it. `TraceKind::Handoff` and `TracePayload::Handoff` stay too, they are part of what a stored row may say.
- The line `handoff` of the first host (`ade-core/tests/fixtures/wire/1.jsonl`) is now passed over as unknown instead of read. `what_the_first_host_said_is_still_read` says so by name: every other line is read, this one is passed over. No host ever sent it.
- A commit is decoded by its `encoding` header only when its bytes are not UTF-8; without a header, or with a name `encoding_rs` does not know, it is read as before. `encoding_rs` was already in the workspace for `ade-files`.
- When the search for moved files cannot read a blob, the files of a commit are compared again by their ids alone: a file that only moved is still a move, one that moved and changed shows as a deletion and an addition. The reason of the first failure is not written anywhere: `ade-git` has no journal.
- A content that is missing is "not downloaded" only in a repository that promises to fetch it (`remote.<name>.promisor`, `extensions.partialClone`). Anywhere else a lost object stays the fault it was, on the page of a commit and in Changes.
- Not healed: `ISO-2022-JP` is seven bits, passes as UTF-8 and is shown with its control signs. `ISO-2022-KR`, `ISO-2022-CN` and `HZ-GB-2312` are read as before, not replaced by one sign.
- The colour of a line follows what the lines above it in the same hunk left open, the old and the new text apart; side by side the left half follows the old text. A hunk that begins inside a comment still starts as code: the lines before it are not read. A text whose end looks like its beginning (`"""`, a backtick) is followed only in a hunk that begins at the first line of the file: elsewhere its end would be taken for a beginning, and once such a sign was met the rest of that hunk is read line by line, as before this branch.
- Only the lines that are shown are read for it, not the whole hunk. Not measured: `tests/perf/review.rs` uses `.txt`, which has no language.
- In a card of the chat every quiet line (a heading of a hunk, `@@ edit 2 of 3`, the line about what is hidden) begins anew: the colour does not cross a break. A text of many lines is followed there only in a new file (`-0,0 +1`): an agent over ACP may send a piece of a file numbered from 1.
- `ade_ui::drawn_whole_as` says whether a line was drawn in one colour from end to end, and which. Tests ask it; nothing else does.
- A file that moved and whose content is not here says both: where it moved from and that it is not downloaded.
- The two new lines (`panel::not_on_this_mac`, `panel::not_followed_live`) have Kazakh words written by the agent, not read by a speaker. They belong to the reading of Б-12.

*The parts and their names*

- `FileDiff::not_here` stands beside `binary` and `too_large`: the content is in none of the packs of this Mac.
- `Watching` in `ade-ui/src/cockpit/git/watching.rs` is `Opening`, `Live` or `Blind`. Before, a watch that failed looked the same as one that was still opening.
- `Versions` in `ade-ui/src/syntax/versions.rs` walks the lines of a hunk and says what each one begins inside, in the old and in the new text; `Opens` in `ade-ui/src/code/opens.rs` keeps that for the lines of a diff.

**Debts of the window: several answers, a failed agent, Stop** (`super/debts-window`)

- New words for a reader of Kazakh (Б-12), all in `team`: `nobody_starts_again`, `ask_again`, `again_draft`.
- Open for the owner: the row of the list still shows only why (two lines at most); the next step stands on the page of the agent and on the plate under the pointer. A button in the row itself would be a new look of the list and was not made.
- The limits of ten minutes for a commit and two for a push stay for the case nobody looks.
- New words for a reader of Kazakh (Б-12), all in `git`: `commit_stopped_by_hand`, `push_stopped_by_hand`, `commit_still_runs`, `push_still_runs`, `is_stopping`.
- How the stop is proven: `ade-git` with real processes (`commit_hooks::a_hook_that_never_ends_is_stopped_with_everything_it_started` was there, `push_stopped::a_push_that_hangs_is_stopped_by_hand_and_sends_nothing` is new); `ade-ui/tests/all/git_stopped.rs` for the row, the button and the note; `cockpit::review::stopping::tests::the_window_is_woken_by_itself_once_a_commit_has_run_long` for the timer that wakes the window after three seconds, red without it. The driver did not show the row over the hook it was given, and the reason is its clock, not the window: every 50 ms of the clock of a script waits until the background falls quiet, for up to 5 s of the wall, so three seconds of that clock outlast a hook of 12 s. With a hook that sleeps for minutes (`wait 3100`, then `find id:changes-stop`) the row can be shown; that picture was not taken. Measured with the driver on a real folder (`--data`, a `pre-commit` that sleeps 12 s, `GIT_TRACE`): `git commit` ran from 03:32:20.9 to 03:32:34.0, the window wrote no line of its log for the whole of it, and `find id:changes-stop` after 1.5 s and 4.5 s of the wall answered only once git had ended. So there `Stop` is pressed before git begins, and the row over a running hook was not seen in a picture: that wants a real window, which an agent does not open.
- Open for the owner: `Stop` is offered for a commit and a push only. A merge, `Get` and `Discard all` stay without it: a merge already steps back by itself, and stopping a discard half way was not thought through.
- Seen in a picture through the driver: the page of a failed agent while the main agent leads (scene `team`, `next 4`, `cmd-shift-t`, three times `down`, `enter`). Not seen: the same page with `Ask to start again` (no scene ends the turn of the main agent after a failure), the card of several answers (no scene), the row with `Stop` (above).
- What Claude Code takes and gives for several answers was seen in one live talk with 2.1.358 on 2026-12-28 and is kept as `crates/ade-bridge/tests/fixtures/several_answers.jsonl` (`several_answers::what_claude_code_recorded_is_read_and_answered_in_its_own_words`); the facts stand in `.ade/docs/claude-code-notes.md`. In short: labels joined by `, ` in the order they were chosen; a hook that answers with such a string is taken as it is. An answer of the terminal that holds words of the person's own is shown as skipped, as it was for one answer.

*The parts and their names*

- **Several answers.** `ade_core::Picks` is a set of places of options (kept as a list of numbers, at most 32). `TracePayload::Question.several` is `None` for a question of one answer and the chosen set for one that takes several; `answer` stays what the version before reads, `chosen` with the first place or `skipped`, so a history written now opens in an Usta of yesterday (test `several::several_answers_are_kept_beside_an_answer_the_version_before_reads`, a copy of the former enum reads the new row). The schema is not raised. A set travels from the window as its own `UserReply::Several`; a window of yesterday never sends it and a host of yesterday never shows such a card. The bridge (`engine/questions.rs`) no longer hands such a question to the terminal, except when a label holds a comma: then the one line Claude Code takes cannot be told apart. `Question::taken` turns one answer into a set of one and refuses an empty set, a place that is no option and a set for a question of one answer; `Question::said` joins the labels for `updatedInput.answers`, `Question::heard` reads the one line of the terminal back into a set. In the card the set lives in `Options::picked` beside the focus handles (`cards/held.rs`, `cards/several.rs`); Home does not offer such a question (`home/wants.rs`), one click there would send one answer.
- **A failed agent of the team.** `team/fell.rs`: `Fell::of(member, picture, cast)` holds why, what comes next and, when the agent is not the main one and whoever launched it is no longer open (`words::is_led`), the draft for the main agent. The page draws why (`TEAM_WHY`, body) and the next step (`TEAM_NEXT`, meta, muted) under its head, and `Ask to start again` (`TEAM_AGAIN`, `.offered`) first among the ways. The button calls `Cockpit::offer_draft`, the same way a log or a comment reaches the message box; nothing is sent. `words::failure` now says `team::nobody_starts_again` where it said nothing: an unknown cause and nobody who leads.
- **Stopping git by hand.** `ade_git::Limit` could always be ended early; now a push takes one too (`push_within`, `push_limit`, `commit_limit`, `commit_seen_within` is public). `cockpit/review/stopping.rs`: every git action of the window gets `Limits` (one for a commit, one for a push); for `GitWork::Commit` and `GitWork::Push` they are kept in `Reviews::running` with the moment of the start. `Cockpit::git_runs_long` answers after `waits::GIT_RUNS_LONG` (3 s), `Cockpit::stop_git` ends both limits and remembers that a person asked; `git_done` then says `git::commit_stopped_by_hand` or `git::push_stopped_by_hand` as a plain note in place of the fault of the clock, and only of that one (`fault::ran_out_of_time`): a refusal that came at the same moment is still told. The row (`panel/changes/stopping.rs`, `CHANGES_STOPPING`, `CHANGES_STOP`) is the shape of "Bring into the project": a quiet sentence and a word button at the right, over the buttons of the foot.

**Debts of the store: a woken agent, a connection that only reads** (`super/debts-store`)

- Nothing new is stored and the schema is not raised. Who an agent was is read from rows the history already keeps, so a history written by the version before leads its agents back as well, and the version before reads a history of this one as it always did.
- How it is proven. `ade-bridge/tests/all/woken.rs` writes a talk through a real bridge and a real history file, drops the bridge, the bus, the recorder and the store, opens them again on the same file, wakes the agent and reads the team from the history: one team, one member, its task, two rounds. Four cases of it: an agent that went apart, one the turn waited for, one that is written to by its name, and a history that opens after the first hook. A fifth holds the history that opens only after the agent woke, see below. `ade-host/tests/all/ledger.rs` does the same through a host that is stopped and started again, `ade-ui/tests/all/woken_agents.rs` through the window that opens its history, in both orders of bridge and history, and through `hearing::settle`, the place where the window without a host hands the history to its bridge (`woken_agents::the_bridge_the_window_settles_is_given_its_history`, red without its two lines). All were seen red with the recall taken out. `engine::recall::tests` hold the waits without a clock of the wall: a history that does not answer holds the first hook for two seconds of the paused clock and no later one, a wait that was cut short is asked for again, and a history that could not be read is asked again.
- **A history that opens after the agent woke.** When the bridge is given the history only after a woken agent sent its first hook of this life, the agent stays where this life met it: a team of its own without a task, which ends when it reports. That is what every woken agent got before this branch, and it lasts for this one wake. Moving it to its launch at that moment was tried and is worse: its steps so far stay behind as a second member that never ends (`woken::a_history_that_opens_after_the_agent_woke_neither_splits_it_nor_leaves_it_at_work`, seen red on both counts). The window is open while a host has announced its bridge and its ledger still opens, while a window without a host opens bridge and history side by side, and when the read takes longer than two seconds.
- Not seen with a real Claude Code: a wake after a real restart. The hooks of the tests are those of the recorded talks (`SendMessage` with `resumedAgentId`, then `SubagentStart` with the same `agent_id`).
- A limit that stays: the window reads the team of the last eight turns that had a crew. An agent woken from further back is led back by the bridge all the same, but its old team is not on the screen, with or without a restart.

- The wait, measured on this Mac at `406e36422`, debug build, a history of one chat with one row: another connection holds `BEGIN IMMEDIATE`, a write of the store stands at it, and 0.3 s later `Store::last_page` is called. Before: 5.12 s, 5.05 s and 5.06 s in three runs, which is the busy wait of SQLite that the write sits out. Now: 0.16 to 0.47 ms in five runs, and the write still waits when the page is back. The test that measured it slept and held a speed, so it is gone; `store::reader::tests::a_chat_opens_while_a_write_waits_for_another_program` holds the order instead: it waits until the write has the lock of the store, reads the page, lets the other one go, and the write must then succeed. Without the reader the write has given up by then, after five seconds.
- What goes through the reading connection: the pages of a chat (`last_page`, `last_page_from`, `what_came_before`, `page_before`, `page_back_to`) and who joined a chat (`joined`). Every other read still goes through the connection that writes and waits behind a write as before: the list of sessions, projects, the search, spending. They were not the debt.
- Not measured: a real window with a real second program at the file. The test of the window that holds the file with `sqlite3` (`after_lag::a_card_the_disk_has_not_taken_yet_still_comes_to_the_screen`) passes as before.

*The parts and their names*

- **Who was launched by which row is read from the history.** The claim that the id of an agent stands only in the answer of the launching row was half of it: every report row keeps it too (`TracePayload::Report.agent`) and stands under the launch (`parent_id`). `ade_core::Joined::among` reads both: a launch that went apart names its agent in its answer and is believed first; an agent the turn waited for is known by where its latest report stands. An id that an agent only quotes in its answer ties nobody. `Store::joined` reads the rows of the kind `subagent` of one chat through the index of landmarks, the newest 2000, and leaves out a row it cannot read.
- **The way from the history into the bridge** is `ade_bridge::Recalls`, a handle of the bridge that is given the store by whoever owns both: the host when its ledger opens (`clerk::stands`), the window through the cockpit (`Cockpit::agents_recall`, `use_store`, whichever comes second). Nothing crosses the wire between host and window. A chat asks once in the life of a bridge, before its first hook is taken (`engine/recall.rs`); while no history is given it asks again with the next hook. The hook waits at most two seconds for the answer; a slower answer is taken with a later hook.
- **What comes back** is the group, the kind and the name: `Crew::came_back` puts the agent under its launch unless this life already met it, `Roster::came_back` keeps the name so that a letter to `porter` finds it. At most 256 agents, the latest, as many as a crew keeps. A name that an agent of this life carries is found before the same name from before, and of two from before the later one keeps it (`roster::tests::a_name_of_now_is_found_before_the_same_name_of_an_earlier_life`).
- **A connection that only reads.** `Store` holds a second connection to the same file beside the one that writes (`store/reader.rs`): opened read-only and told to change nothing, so one writer stays one writer. Each of the two is held by a test of its own: `SQLITE_OPEN_READ_ONLY` by `store::reader::tests::the_reader_is_opened_for_reading_only`, `query_only` by `…the_reader_is_told_to_change_nothing`. One would do; the second is a spare. The history is in WAL (`dressed` sets it), where whoever reads does not wait for whoever writes and sees what was committed before its read began; a read is one read transaction, so a page is of one moment. Both connections keep the busy wait `rusqlite` gives every connection, 5000 ms (`inner_connection.rs`); the reader meets it only where WAL makes a reader wait, not behind a writer. A history without a file has no second connection and reads as before: one in memory, and one opened as `:memory:` or with an empty path, where a second connection would be another, empty history (`store_reader::a_history_without_a_file_is_read_through_the_one_connection_it_has`). The reader is opened at the file SQLite names for the writer. A file whose reader could not be opened reads as before too.
- **It is closed and opened with the writer, not opened for every read.** A history is replaced at one place, `Store::moves` (behind `Store::renew`, `Store::change_over` and `Store::read_anew`), and comes back at one place, `Store::lock`. `moves` closes the reader first, under the lock of the writer, then the writer, then lets the file change; `lock` opens both again (`store::reader::tests::a_chat_of_a_history_begun_anew_opens_while_a_write_waits` and `…read_anew…`, red without the line that opens the reader again). Between the two no reader exists and a read goes through `lock`, which opens the new file or says that it cannot. So no read crosses a change and none is served from the file that left. Opening for every read was not taken: it would need the same lock against the moment the log of the old file is already moved and the new file not yet in place, and would pay for an open and a parse of the schema with every page.
- **The order of leaving is held by tests.** The reader leaves before the writer wherever both go (`moves`, `closes`, the order of the fields for a drop), so the writer is the last at the file and SQLite folds the log into the one file as it did: a kept copy and a closed history have no `-wal` beside them (`store_reader::a_history_begun_anew_at_work…`, `…a_history_that_is_closed_leaves_one_file…`, both seen red with the order turned).
- **The four ways a history is replaced**, each with a test that was seen red with a reader that stays: begun anew at work (`Store::renew`), prepared by another and put in place (`prepare`, `Store::change_over`, the way of a host), gone back to a copy (`go_back`, `Store::read_anew`), set aside (`set_aside`, `Store::read_anew`). A fifth holds the gap: a new file that does not open is not read from the old one.
- **With a host** the window reads its own two connections while the host replaces the file, and both stay on the file that left until `read_anew`, as the one connection did before. Nothing about that changed.
- **Left as it is after the review:** no test holds the limit of 2000 rows of `Store::joined`; after a history that came late, up to 256 agents from before count as heard just now, so a crew above 320 would forget resting agents of this life first.

**The third walk of a stranger** (`super/third-walk`)

- `ade_git::join_in` merges `origin/<base>` into the project folder through the same `join` that merges a session: it foresees a conflict with `merge-tree` and then touches nothing. It runs only from the button `Merge`; `take_in` still only steps forward.
- `Push` is not offered beside `Merge`: the line appears only when the server has commits the folder lacks, so a push would be refused.
- After a refused merge the button stays `Merge`, whatever was in the way (a file both change, a file of yours, a fault): the person may have changed the folder by hand, and a second press is honest.
- Words changed: `taking::own_commits` (en, ru, kk). Words new: `taking::join`, `taking::both_change` (en, ru, kk). The Kazakh is written by the agent, not read by a speaker: Б-12.
- Who collides: `Cockpit::who_changes` orders the sessions of a folder by the state of their edit of the file (loose, then committed), then by the time of that edit, then whether the session is at work, then by when it began. `updated_at` is out of it: any news of a session moved it. In one folder the history is one line, so if any edit of the file is outside the other branch, the last one is.
- Not healed there: when the change that collides is the person's own (no session edited the file after the other branch was cut), the last session that edited the file is still named. Usta does not know which commit belongs to which session.
- `Working` that holds a ready row (pictures 15, 16, 33 of the walk) is the list keeping its order under the pointer, as it is meant to: five seconds after the last move of the pointer, then it lets go. Driven with a clock that goes, in the story of `--demo`: the pointer is moved onto the row while it works; 4.6 s later the row says `Ready, tests passed` and still stands under `Working`; at 5.4 s it stands under its project. The stand of the walk took its three pictures with no `wait`, and its clock stands between orders (`offscreen/clock.rs`), so there the five seconds never passed. No code changed for this place. Not looked at again: the half of picture 33 that is Home. Seen on the way: the tooltip of the row under the pointer keeps the words it was opened with (`Running tests` beside `Ready, tests passed`).
- The two counts of copies, as they are. The window: the limit of the project (at most `MOST_FOR_A_PERSON`, 4) plus one for every copy whose session only answered and changed nothing (`Pool::holding_nothing`, at most 4 more); a copy with edits or commits fills a place, so with a limit of two the refusal comes at the fifth session. The queue (`ade-host/src/queue/places.rs`): `MOST_COPIES`, 12 copies of a project, whatever the limit of the project says, and enough disk. They are two rules on purpose (a night may run more than a person starts by hand), so a task of the queue can get a copy right after the window refused one. Not changed here; whether the queue should honour the limit of the project is a decision for the owner.
- `Free` ends the session (`end_session`: the agent stops, the conversation stays and can be resumed), because a copy is let go only when its holder is no longer in use. The pool then gives that folder to the next session at once: a freed slot is taken before the limit is looked at. Only a session that `End session` would end without a question is named: no second terminal, no message in the queue, no device. At the press the pool is asked once more in the background, and only those that still hold nothing are ended; when none is left the notice says what is true then and nobody is ended. One press ends all that are named, as the words say.
- Words new: `fault::one_only_answered`, `fault::some_only_answered`, `fault::free_worktrees` (en, ru, kk; Kazakh by the agent, Б-12).
- An edit that was taken back is known from the record of edits (`sharing/edits.rs`): git showed its file as changed, then showed it no more with no commit after the edit, and the session rested when it went. So an edit of a file git never shows (ignored, outside the folder) and an edit the agent put aside itself in the middle of its work leave the words as they were, `Finished, not checked`. When an edit is heard and git already shows its file as changed, it counts as seen at once; nothing is judged from a look at the folder that may be older than the edit. A file is the one git shows only by its whole path: the folder of the session, or the root git names, plus the path of git; an edit given without a folder is compared as it is. The same comparison (`Looked::shows`) serves the look of git and the moment an edit is heard. Before, the end of the path was enough, so `cache/src/menu.js`, hidden from git, passed for `src/menu.js`. A folder reached by another name than both roots (a link) is not recognised: its edits are then never seen and the words stay `Finished, not checked`. A session whose work was committed or merged is not touched by this rule. After a restart nothing was seen dirty, so an undone edit reads `Finished, not checked` again.
- A second edit of the same file starts its record anew, so an agent that takes its own edit back by an edit stays `Finished, not checked`. What this half still said wrongly, `Answered, no files changed` over work that only left the sight of git, is healed under "What the third walk left".
- `cockpit::sharing::tests` holds the cause of the fault this branch once made itself: hearing an edit lands nothing; only a look of git that came after the edit does.

*The parts and their names*

- `Taking::Stays` carries an `Offer` (`Take` or `Join`) beside its reason: the reason and the act that answers it cannot part. Both rows (`session-take`, `changes-take`) take the label of the button from it.
- `Cockpit::is_told_at_the_foot` is the one place that says whether the foot of Changes already tells the taking of a session: Changes of that session is in sight and its folder is read, for without a git view no foot is drawn.
- `Pool::who_hold_nothing` names the holders that `holding_nothing` only counted. `Refused` in `cockpit/slots/problem.rs` carries them from the background, where the pool is read, to the window, where the sessions have names; `Mend::FreeWorktrees` is the act.
- `signal::asked_at_the_end` gives the last line of the last answer as it was written: a heading mark (number signs followed by a space; `#58` is not one), paired `**` and the backticks of code are taken off, what stands inside code is left as it is, and hidden or two-way signs are spelled out by `ade_core::revealed`. It gives nothing, and the card stays with `Asks you`, when the line cannot be told whole: an item of a list, a lone `*`, a code that is not closed, more than 240 letters. It is not cut into sentences. It is read on every frame of Home for the one session on the card and is not kept.
- `shortcuts::asks_where_it_pushes` is the one way to the question before a push: the step `Push` of the palette and the row of Home both go through it. When the push is not possible at that moment (git is busy, the branch is already there) the session opens with its changes and nothing is asked.

**What the third walk left** (`super/walk-rest`)

- The words after a restart. Of the two ways the backlog named, the talks are read; nothing new is stored. A session row in the store has columns, so a kept turn would be a new column and a second teller of the turn beside the talk, and a session that rested under 0.11.0 would still say `Finished`. Read from the talk, every row is right at once, and the version before reads the store as it did.
- `Store::last_turn(session, most)` gives the events from the last request of the person on (a request passed on to a subagent does not begin a turn), with the families of its subagents. It looks for the request among the newest `most` events and gives nothing when it is not there: a turn is told whole or not at all.
- The window reads it in the background (`cockpit/last_turns.rs`, 600 events at most, the size of a talk kept aside) for every session that rests and whose talk in memory does not reach back to its request: when the store comes, and whenever a session changes, so also for a session that was at work over the restart and rests later. Each session is asked for once; after the window missed events, and after a cut, it asks again. Every reading has a number and a session remembers the number it was last asked with: what a reading with another number brings is dropped, so a reading that began earlier and ended later cannot replace a fresher one (Bugbot on PR 63).
- `Turns` keeps what was read beside what it tells from memory. A talk in memory that has its request tells the turn alone. One that lacks it (a check or an answer heard after the restart) goes on from the stored turn: an edit and a run are added, a check judged again replaces its earlier verdict, the last words decide whether it asks.
- For the moment between the first frame and the read the row says what it said before this branch, `Finished`. The words come after the whole reading, not session by session; measured in the review on a build without optimisation: 200 sessions with turns of 40 events 0.15 s, with turns of 590 events 2.17 s. The frames of the list in a real window were not counted. A turn of more than 600 events is not read and stays `Finished`.
- A turn whose beginning left the memory. A session that is not on the screen keeps its last 450 events once it holds more than 600, and the cut keeps the request itself. `Turn::of` took such a request for the whole turn and said `Untouched` over a turn whose edit had left the memory: `Answered, no files changed` over a turn that edited, on `beta` too, and after this branch also with a stored turn of the request before glued to its end (the review of PR 63 found it). Now a request that stands in the part the cut kept in front tells only when it was asked: the files are unknown unless an edit is still in memory. A stored turn goes on in such a turn only when it is of the same request; a cut forgets what was stored of the session and that it was asked for, so the turn is read from the history again when the session rests: whole up to 600 events, otherwise `Finished`. The cost is weaker words where the cut fell exactly behind the request and lost nothing.
- Not healed by this: an edit that was taken back before the restart reads `Finished, not checked` after it, because what git showed is not kept (`sharing/edits.rs` begins empty).
- The tooltip of a row. `Told::when_asked` built the words once, when the tooltip opened. Now the tooltip asks the cockpit each time it is drawn for the line of its session, which the row has worded already, and builds its own words only when the session or that line is another one, so it says what the row says, also over a row the list holds under `Working` for its five seconds. The rows of the list and of Home share it. The tooltips of the cards of Home take their words from the entry Home holds (`Told::of`) and are as they were; `Told::card` had no other caller than this one and is gone.
- `Working` and Home, looked at with a clock that goes (pictures in the proof folder of the night, `walk-rest-proof`): the list holds a ready row up to five seconds under the pointer, as meant; Home holds nothing, a row of Home stands under `Ready` as soon as it is ready, also with the pointer on it. What picture 33 of the walk showed on Home was the frame of a clock that stood. The story of `--demo` leads the window to the chat until the turn is over, so Home is opened by `click id:sidebar-home` after it.
- Left to the owner: whether a row that stopped working should be held under `Working` at all. Nothing of that behaviour changed.
- Work out of the sight of git. Usta now knows the two places a tracked edit can go to without a commit on its branch, and says the weaker true words when one of them changed between the look that showed the edit and the look that showed it no more. It does not say where the work went: that would be new words for two rare cases, left out.
- `ade_git::Elsewhere` stands in every `Snapshot`: the commit `refs/stash` names, and the last line of the log of `HEAD` whose two commits differ (both ids and its second). A `git reset --hard`, a `git checkout -b` and a stash write lines with the same commit twice, so they are not a way; a commit elsewhere and the way back are. It is read from the end of the log and stops at the first such line.
- `Elsewhere::took_nothing_since` is true only when both are as they were and the log of `HEAD` could be read. A repository without that log (`core.logAllRefUpdates` off) never says `Answered, no files changed` over an undone edit: Usta cannot tell there whether `HEAD` travelled.
- A new file (git showed it as untracked) that git shows no more is never taken for undone: without a look at the disk, which the window does not take on its own thread, deleted and hidden are the same. So `rm` of a file the agent made, and `git clean -fd`, read `Finished, not checked`: weaker than the truth and weaker than `beta`, until the next turn. The reading of git runs in the background anyway and could tell which new files still lie there.
- Weaker than `beta` in the same way: an undone edit in a repository whose log of `HEAD` is empty (`git reflog expire`, `git gc` after ninety quiet days), not only in one that keeps none.
- A possible untruth, set up by hand in the review: a look of git between the writing of `refs/stash` and the reset of the files takes the stash for one that was there before, and the row says `Answered, no files changed` over work that lies in the stash. How often a look falls there by itself was not measured.
- `sharing/looked.rs` holds what a look of git tells the record of edits (`Looked`), what is kept of the look that showed an edit (`Seen`: was it new, what stood elsewhere) and the one way both places that look at git build it (`Shown::by`). `Edit` keeps the `Seen` of the last look that showed it where it kept a bare `was_seen`.
- The stash is one for all copies of a repository, and a copy does not look when a stash is made in another: any stash anywhere in the repository since git last showed the edit keeps an undone edit at `Finished, not checked`, however long ago that look was.
- The three tests of work that left the sight of git waited for words that stood there already. They now wait for the look of git that came after the change, which they see in `Cockpit::has_loose_work` turning to `Some(false)`, and only then read the row once.
- Not seen by this: `git update-index --assume-unchanged` or `--skip-worktree` on an edited file, and a stash or a commit made in the seconds before the first look that shows the edit.
- The queue and the limit of the project: not changed, on purpose. The window and the queue take their copies from one pool; the window asks it with the limit of the project (plus the copies that only answered), the queue with twelve (`queue/begin.rs`, `COPIES`; `queue/places.rs`, `MOST_COPIES`). A task that is over holds its copy until the person has seen it (`QueuedTask::holds_its_copy`). Under the limit of the project, two by default, a night would therefore stop after two tasks, and the map (`queue.md`: `two at a time, each in a worktree of its own`) and `docs/VISION.md` (the evening: the tasks of the night go on without the person) promise that it does not. So the two counts stay, and the backlog names the three ways the owner can choose from. Seen beside it and left: a task that waits because of the twelve copies says `needs 15 GB free on this Mac`; a new variant of `QueueReason` would say it truly, but the version before reads that column and cannot read a variant it does not know. An optional field beside the old reason, or words made in the window from what it knows, would do it softly; the backlog says so.
- The line of work without the pointer: not begun. It is a matter of look, and the look of the window is being chosen.
- The free room of the disk comes to the queue through a seam. The round of the queue and the copies of variants read the disk of the Mac themselves, so with less than 15 GB free the tests of the queue in `ade-host` waited for ever (`Elapsed`), also on a clean `beta`. `ade_host::Mac` now carries what the host asks this Mac for: `feels` (the network), `doors` (the forges) and `room` (the free bytes at a folder); `run` gives the real ones, `run_feeling` takes them. The house of the tests tells the room it wants (`House::room`, plenty unless a test says otherwise). The rule itself is held through that seam: under 15 GB a task waits with `NoSpace` and no copy is made, with 15 GB it begins; variants that lack room for a copy each say how much they need.
- No word was added or changed: nothing for a reader of Kazakh in this branch (Б-12).

*The parts and their names*

- `signal::Turns::of` takes the talk as an `Option`: without a talk it answers with the stored turn, so `Around` and `sees_who_asks` ask in one way for a session in memory and one out of it.
- `ids::SESSION_TOLD` names the tooltip of a session row; its line is recorded as text, so a test reads what the tooltip says.

**Install and update: what is told is what is done** (`super/install-update`)

Б-38, the first night. The item was two lines, so the work began with a map of what install and update do against what a person is told. What is closed is closed with a test seen red; what is left stands in issue #122 (Б-38).

*How it is built*

- **One plan tells and does** (`ade-bridge/src/install/plans.rs`, `steps.rs`). `Installer::would_install` and `would_remove` return `Steps`: every write with its bytes. `Steps::told` names the files and what happens to each (`Makes`, `Changes`, `GivesBack`, `Removes`), `Steps::are_done` writes exactly those bytes. `install` and `remove` are the two in a row, so there is no second way to change a project. A file that already is what it should be is not written again. The window never carries out steps it looked at earlier: it counts them for the words and plans anew when the answer comes.
- **What stood there before** is kept in Usta's own data folder, `bridge/before/<hash of the folder>.json`, folder `0700`, file `0600`: the text of the settings file (or that there was none, and whether `.claude` was made), and whether the line in `.git/info/exclude` is Usta's. It is the only copy of the person's file, so it leaves only after the file is back: a leave that fails keeps it whole, and only a leave whose every step went through forgets it or cuts it down to the line in git. An install writes it before its first step, because that step writes over the file; an install that fails before it wrote the settings puts the earlier record back and takes away a folder it made. `Debug` of the steps prints lengths, never the text.
- **Byte for byte or honestly not**. The old text is given back only when the file, without Usta's lines, still holds what it held (compared as values, order of keys aside). Otherwise the rest is written anew and the step is called `Changes`, never `GivesBack`. A file without a line of Usta is never touched by a removal.
- **The line in git** goes unless a linked worktree of the project still has a settings file, which would show up in `git status` there. A file that cannot be read now, or that is a link, keeps the line known as Usta's for a later leave; only a file that is gone or that no longer holds the line lets it be forgotten. Without a record the line is never taken: a person may have written the same line. `Steps::keeps_the_line_in_git` says before the leave that it stays.
- **The window** (`ade-ui/src/cockpit/farewell.rs`): `Farewell` counts the steps of `would_remove` on a background thread; `settings/projects.rs` and `projects::confirm_removal` build their question from it. The note of every question now has the id `question-note`, so a test reads what a person reads; a picture of an earlier question with and without that element is the same byte for byte.
- **The update** (`ade-release/src/finish.rs`, `arrival.rs`): the mark `replaced` is written before the exchange and the exchange is refused without it; the mark and the exchange are one step, `arrival::marked_as_new`, and an exchange or a mark that fails leaves no mark. An arrival is said only by the mark `arrived`, as before; a new version that cannot make that file renames `replaced` into it, which needs no room. A mark that somebody else takes away is no arrival. The finisher of 0.11.0, which runs the first exchange to this version, understands it without a change.

*The map: install and first start*

| What Usta touches | Where | Told before | State | Closed by / left |
| - | - | - | - | - |
| `<project>/.claude/settings.local.json`, hooks | `ade-bridge/src/install.rs:80`, called from `ade-ui/src/cockpit/commands.rs:82` (add), `terminals/lent.rs:54` (every start of Claude Code), `cockpit/agent.rs:104` (outdated lines), `cockpit/wiped.rs:27` (a terminal), `ade-host/src/queue/begin.rs:114` (queue) | nothing in the window, one sentence in the README | not shown | left: no line before a project is added |
| the same file, taken back | `install.rs:84`, from `cockpit/commands.rs:92`, `cockpit/farewell.rs`, `rehouse.rs` | `settings::leaves`: "everything of yours stays" | shown but not true: written anew, `{}` deleted, `.claude` left | closed, `fix(bridge)` |
| line in `.git/info/exclude` | `install/out_of_git.rs`; two more writers past the steps: a worktree slot (`ade-host/src/copies.rs:146` through `ade-git/src/actions.rs:77`) and `git init` (`ade-git/src/begin.rs:34`) | nothing | not shown, never taken back | Usta's own line with a record: closed, `fix(bridge)`; a line of an earlier version stays and the question says so; the two other writers left |
| what the removal will do | `settings/projects.rs`, `projects.rs:346` | static sentence; "The files on disk stay" | shown but not true | closed, `fix(projects)` |
| "A chat offers to put them back", "Without them the chats stay empty" | `words/settings.toml` | said | shown but not true: `Installer::mends` writes them at the next start, chats work without the file | closed, `fix(projects)` (words) |
| hooks in worktree slots | `ade-host/src/copies.rs:140`, taken out only when a free slot is collected (`copies.rs:94`) | nothing | not shown | left |
| `<project>/.git/usta/` checkpoints | `ade-git/src/checkpoint/shadow.rs:14` | nothing | not shown, never removed | named in the README; left |
| `~/.ade/worktrees`, `~/Library/Logs/Usta` | `ade-ui/src/launch.rs:145`, `storage.rs:37` | README | shown as it is | |
| the host `usta-host`, sockets in the data folder, no port | `ade-ui/src/terminals/host.rs:78`, `ade-host/src/place.rs:6` | README; the question at a quit | shown as it is | |
| installer, update and sign-in of Claude Code | `ade-bridge/src/readiness/step.rs:21` | the exact command under the button | shown as it is | |
| `claude mcp add`, `git config --global`, `.ade/config.toml`, agents and skills | by a press of the person | the command or the form | shown as it is | |
| login items, launch agents, shell profile, keychain, links in `/usr/local` | none in the code | | nothing is done | |

*The map: update*

| Step | Where | What a person sees | State | Closed by / left |
| - | - | - | - | - |
| offer: wakes hourly, asks when the last answer is four hours old, on by default | `ade-ui/src/release/known.rs`, `ade-core/src/prefs.rs:142` | the feather; README | shown as it is | |
| quiet download and install at a quit | `release/ahead.rs:119`, `:216` | the switch in Settings | README said "loads", not "puts in place": not true | closed, docs |
| download, hash, signature, notarization, copy beside, trial start | `ade-release/src/fetch.rs`, `image.rs`, `stage.rs`, `begins.rs` | "Downloading n%", then "Checking the file" for all the rest | merely unsaid | left |
| restart: host, agents and terminals stop | `release/asks.rs:26`, `quit/apart.rs:43` | a question when somebody works; an agent that rests is stopped unasked | the feature map said "never without a question": not true | closed, docs |
| exchange, mark, open | `ade-release/src/finish.rs:215` | nothing | the mark was written after the exchange and unchecked | closed, `fix(release)` |
| the new one stays | `arrival.rs:45`, `finish.rs:275` | nothing | a mark that could not be written took a good version away, with "did not start" | closed, `fix(release)` |
| the new one does not start | `finish.rs:196` | "Did not start", the old one is back | shown as it is in the main case | left: after an install at a quit a version that dies before its own guard; a version that hangs; an old copy that cannot be proven |
| failures with their own words | `release/told.rs:67` | ten kinds have words and a button, the rest is "Did not work, macOS did not do…" | the feature map said "every failure": not true | closed, docs; the words left |
| failures of the quiet way and of the finisher (`quit`, `Taken`) | `release/ahead.rs:149`, `finish.rs:150` | log only | not shown | left |
| what stays on disk | `.Usta.app.update` beside the app until the next start, the image until arrival | nothing | merely unsaid | left |

The old version after a failure: seven tests of staging in `ade-release` hold it in place, whole and with nothing beside, and four tests of the exchange start it for real. No test starts it after a failure of staging, where the app itself is never touched. The line numbers of the update side were read by a helper and checked by hand only in `finish.rs` and `arrival.rs`.

*A debt this night showed*

The tests of the exchange in `ade-release` (`finish::an_old_copy_that_was_changed_meanwhile_does_not_come_back`, `a_new_usta_that_does_not_start_gives_the_place_back`, `a_copy_that_somebody_holds_is_not_cleaned`) fail in a whole run on a Mac under load and pass alone and with `--test-threads=4`. Measured at a load of about 22: the sources of `beta` failed two whole runs of three, this branch passed three of three in four threads. They give the new program one second to be seen (`AT_ONCE`), and a loaded Mac starts a shell script later than that. The tests were left as they are.

*Decisions taken alone*

- The record of what stood there before lies in the data folder, not in the project: nothing new appears in a repository.
- A link in the place of the settings file or of the exclude file is refused, also when it leads to a file inside the project. Writing through it would put lines with a path of this Mac into a file that may be committed, and the line in git would not cover it. The state has a ground of its own, `Ground::LinkedSettings`, which is quiet and does not keep Usta deaf: the agents Usta starts bring their hooks along, so a session and a task of the queue in the main folder go on. Only a `claude` typed in a terminal of such a project is not heard. When the file behind the link holds lines of an older Usta, the queue still does not begin there: those lines would speak a second time and Usta cannot take them out.
- The line in `.git/info/exclude` of a project an earlier version was added to is left: it reads the same as a line a person would write, and taking a person's line away shows a file with keys to git.
- A read-only settings file is still written through, as before; its rights and, on removal, its bytes come back. Refusing it would silence a typed `claude` in that project.
- Writing the record is tried, not required: without it the removal does what it did before and says `Changes`. Known: this is the one state from which a leave removes a file of the person, the one that held only `{}`; a file with more in it is written anew. No value is lost. It stands in the backlog.
- That Usta writes its lines again at every start of Claude Code is two days old and deliberate (`super-final-hooks`). The words were made true, the behaviour was left.
- A mark that cannot be written is told as `NoRights` with the folder of the update. On a full disk the advice in `why_no_rights` does not fit.
- Nothing was added to the first screen: its heights are fixed and another branch works on its motion.

*The parts and their names*

- `ids::QUESTION_NOTE` (`question-note`): the note of a question of `dialogs::ask` and its kin is one element with a label. Nothing looks different: the quit question drawn with and without it gives the same picture byte for byte.
- A question that has more to say than the decision needs says the decision in two sentences and puts the rest below an empty line, one line for each kind of thing, only the kinds that occur (`Farewell::told`).

**Tests that failed once** (`super/steady-tests`)

- Branch `super/steady-tests`: the tests that failed once in the night of 2026-12-28 and passed alone. Each line: the test, what made it fail, what was changed, how often it failed before and after on this Mac under load. "Narrow" is the module run alone again and again, "whole" is the whole binary of the crate.
- **`ade-ui` `ports::a_worktree_that_runs_nothing_shows_no_page_of_a_neighbour` and `ade-host` `queue::variants::tests::shots::every_other_reason_is_told_as_it_is`: one cause.** Every test has a store of its own, and every fresh store lends block 42000 first. Two tests then served on one port of the Mac: one saw the page of the other (`left: None, right: Some("Not running. … on port 42000.")`), got another block because its own was taken, or its server died with `Address already in use`. A test that serves a page now has blocks nobody else on the Mac has (`OwnPorts`, see Design). Before: `ports::` narrow 17 of 20; the two tests of `shots` beside an old neighbour 2 of 20 (`Address already in use`, and once a picture taken from the server of the neighbour). After: 0 of 20 and 0 of 20.
- **`ade-ui` `services_acts::a_command_that_fails_says_why_under_its_service`, `…the_first_start_asks_and_a_changed_file_asks_again`.** Before a service starts the window asked `lsof` of the Mac who holds its port, also in the tests; where a program of the person holds 5433 the window said that the port is used by that program, and nothing started. The tests now give the cockpit a pretended `lsof`, as they give it a pretended `docker`. Before: 2 of 11 red in every run on this Mac. After: 11 of 11, and a new test holds that a program on the port is named (`a_port_that_a_program_of_the_mac_holds_names_it_and_nothing_starts`).
- **`ade-release`, the three tests of the swap** (`a_new_usta_that_does_not_start_gives_the_place_back`, `an_old_copy_that_was_changed_meanwhile_does_not_come_back`, `a_quit_puts_the_new_one_in_place_and_opens_nothing`): two causes. First: the app runs a staged copy once before it is put in place (`staged.begins()`), the plan of a test did not. macOS checks a program on its first run: measured here 0.45 s for one, and 0.53, 0.95 and 1.34 s for three at once, so the checks stand in one line across the Mac. That first run fell inside the one second the watcher counts. With the copy begun before the exchange, as in the app, the new program speaks 3 to 6 ms after the exchange (six runs). The second (`AT_ONCE`) was left as it is. Second: a hold is a lock on an open folder, and a child of a neighbour test keeps a copy of it from its fork until it starts; a hold that was dropped was still seen held 350 of 3000 times beside eight threads that start programs. The three tests that look at a hold right after it is dropped run in a process of their own. Before: 6 of 10 whole runs. After: 0 of 20.
- **The Mac that stopped starting programs while `ade-release` ran, twice for about a quarter of an hour.** Not a line of checks that grew long: `syspolicyd`, the part of macOS that looks at a program on its first run, fell over. 19 crash reports of it on 2026-12-28; the four that were read are the same (`SIGSEGV` in `Security::Universal::architecture` under `SecStaticCodeCheckValidityWithErrors`), and the log before the one that was read ends with `Failed checking quarantine (error: No such file or directory)`: it looked at a program whose file was gone by then. The log of launchd has it away from 15:06:24 to 15:21:57 and from 15:23:45 to 15:41:58, which are the two stops. The tests of `ade-release` made that happen: each signs apps of its own, runs their programs for the first time and takes its folder away. Counted in the code: 11 first runs in one run of the crate before this branch, 21 after `begins()` came into the plan of a test, 24 with the tests of pull request 61; and the plan began programs in tests that end at once, which is where the file is gone before the look. So the first repair of this branch made it worse. The earliest reports of that day are from before it, so it happened on `beta` too.
- Measured on this Mac at a load of about 34: a program run for the first time 1.18 s and 0.68 s, run again 6 ms, a copy of the same bytes with the same code hash 0.45 s and 0.46 s (looked at again), a hard link to the file 7 ms (not looked at; 0 lines `GK performScan` after three runs of links, 1 after one cold copy). So macOS knows a program by its file, not by its bytes.
- The repair is in the tests (`tests/all/yard.rs`): an app is built, signed and run once on a Mac and kept under the folder of stand-ins beside the other programs tests keep there; `put_app` lays out its files and links the program to the kept one, and after the product copied a staged app out of its image the test links that program too. The script that forges the old copy no longer names paths of its test, so it is one app as well. Before: 46 looks of `syspolicyd` in the minute of the run that felled it, 15 to 32 a minute in the loop before. After: single runs in one thread, the Mac otherwise quiet: 12 looks while the kept apps were made, then 0 in 120 s of the tests of `finish`, 1 in a whole run of the test binary (44 passed in 45 s) and 0 in a whole run of the crate (59 s). Three whole runs of the crate after that, load up to 165 from another session: `15 passed` and `44 passed` each time; `syspolicyd` kept its number from 15:41:58 on and no new crash report came.
- The app itself runs a new copy once before it is put in place (`staged.begins()`): one look at one file that stays, which the app waits for up to 60 s. Nothing of the above happens to a person who updates.
- **The third look of the review: `syspolicyd` fell again in the first second of a whole run of `ade-release`, with 0 looks at the kept apps.** So what the second repair claimed, that a run starts no new program, was not true. The program was a unit test: `running::tests::a_program_is_found_by_its_path_while_it_runs` copied `/bin/sleep` into a fresh folder, ran the copy and took the folder away 0.07 s later, first thing in every run of the crate. Read from the crash reports of that copy: macOS 26 does not run a copy of a program of its own at all (`SIGKILL (Code Signature Invalid)`, `Launch Constraint Violation`); the test was green because a process that is about to be killed is still found for a moment, and its own kill came first (37 ms after the start). Every run left a crash report of a program named Usta and a Mach-O for `syspolicyd` to look at that was gone by then.
- Measured for the repair, each with the count of crash reports of `syspolicyd` (22) and its process (5391) before and after, both unchanged all along. A copy of `/bin/sleep` that is kept, and a hard link to it: killed the same way, exit 137, four runs of probes, four crash reports of killed programs. A hard link to a program macOS knows: it runs, but the system names the file by the name that was looked at last, for every process of that file (`ROOM/Usta` after the start, the first name after a `stat` of the first name, `ROOM/other` after a `stat` of another link), so a hard link cannot stand for a program that is asked for by its path. The test binary by its own path: red in 1 of 2 whole runs at `assert!(!is_running(&program))`, beside fifteen tests that start programs; a program that is being started is taken to show the path of its parent for a moment, that was not looked into further.
- The repair: the test runs a copy of its own test binary that is kept under the folder of stand-ins, one for a build (length and time of the binary), made and run once under a file lock that the test holds to its end. After: the one test alone three times, the unit tests ten times (`16 passed` each) and the whole crate twice (`16 passed` and `44 passed`, 46 s and 41 s): no new crash report, the same process, 0 to 1 looks of `syspolicyd` a run. The cost: 1.3 MB for a build stay in the temporary folder until macOS clears it.
- The same trick elsewhere, found by a search for copies of programs in all crates. `ade-host`, `processes::tests::a_host_from_before_an_update_is_still_the_host` copied its own test binary twice into a fresh folder in every run: the host is now one kept copy for a build (21 MB) and the other program is the test binary by its own path, which is safe there because the test asks by process, not by path; three runs, `3 passed`. `ade-host`, `link::a_host_that_cannot_stand_up_is_told_and_nothing_starts_behind_the_back` copied the built host into its room: now a symbolic link, the product resolves it; three runs. `ade-ui`, `outside.rs` and `far_kill.rs` wrote scripts of their own: now the shared stand-in. Not touched: tests of other crates that write a script of their own with mode 755 into a fresh folder; a script is no Mach-O and felled nothing, they belong to the count of looks by module.
- A kept app of the release tests is now built again when it is not whole (the text of `Info.plist` and of the program, the noise and the seal), and built under a file lock. Seen once: `Info.plist` of one kept app deleted by hand, the next whole run built that app again and passed. That it failed without the check was read, not run.
- Seen and not looked into: a whole run of `ade-ui` made 114 to 160 looks of `syspolicyd` a minute at its height (13:50 to 13:52), so tests of the window also run programs macOS has not seen, and take them away.
- **`ade-ui` `editor_merge_layout::a_medium_window_with_panel_keeps_the_first_conflict_buttons_in_sight`: the product raced, the test was right.** See Changelog and Design. Before: 3 of 20 narrow (`editor_merge`), 1 of 3 whole. A new test opens the file before the merge and was red every time without the repair (`a_file_that_was_open_when_the_merge_began_keeps_the_first_buttons_in_sight`: `mine … y: 656px … not in … 214px … 454px`). After: 0 of 30 narrow.
- The first repair of the editor forgot the place whenever the text moved, also when the editor moved it itself: a window that grew pressed the text against its end, and the next smaller window left the buttons under the edge (found by the review, `mine … y: 638px … not in … 454px`). `a_window_that_grew_and_shrank_keeps_the_first_buttons_in_sight` holds it and is red with the old rule. `editor_shown.rs` holds the other side: who scrolled with the wheel, moved the text by its bar, moved the cursor with the keys, looked for a word, went to another line, or whose file the agent changed is not brought back; with a place that is never forgotten five of the six are red. The bar at the side is not drawn in a test window, so that test moves the text the way the bar does and does not press the mouse.
- The second look of the review at the editor: the page listened for the wheel with `on_scroll`, which is heard only where the pointer stands on the listener itself; over the text the wheel told the page nothing. So a wheel in the frame after a place was shown again was taken for where the editor had put the text, and the next change of the room brought the person back (`brought back: … scrolled: -3702.0`), and the page went on after the agent while a person scrolled. The page now hears the wheel on its way down, before the text takes it (`hears_the_wheel` in `editor/page/body.rs`). `editor_shown::who_turned_the_wheel_right_after_the_place_was_shown_again_is_not_brought_back` and `editor_follow::a_wheel_over_the_text_lets_the_agent_go` are red with the old listener (`left: Some(Goes), right: Some(LetGo)`), and the first is red when a touch forgets nothing.
- The third look of the review at the editor: that listener asked only whether the pointer stood inside the page, so a wheel in the command palette, which lies over the text, let the agent go and forgot the shown place (`left: Some(LetGo), right: Some(Goes)`). The page now asks the window whether the page itself is under the pointer, as a field does. `editor_follow::a_wheel_in_the_palette_that_lies_over_the_text_holds_the_agent` holds it and is red when only the bounds are asked.
- **`ade-ui` `outside::a_file_opens_in_another_program_at_its_line`**, new in the list: failed once in a whole run of this branch while the Mac stood at a load of over 200 (`timed out waiting for the program to be told`), and not in 15 narrow runs. The test pressed its keys two frames after it asked for the file, and the file is read on another thread. It now waits for the text of the file, and the wait says what the program was told. Not shown by a failing run that this was the cause.
- Whole runs of `ade-ui` after: three, each with the two tests of `roles` that are not of this branch red and nothing else of the list; the second also had the test of the line above.
- **`ade-host`, the tests of the queue, are red on a Mac with less than 15 GiB free** (33 and 38 of 195 in two runs here, `Elapsed(())` after a minute, also on the commit this branch was cut from, alone). The queue gives a task no new copy below `LEAST_SPACE`, and the tests ask the real disk. Not of this branch and not changed: `ade-host/src/queue/places.rs` is being worked on in another branch.
- **`ade-bridge` `at_the_end::a_neighbour_that_began_while_going_back_waited_keeps_its_work`: a race of the test, and behind it a race of the bridge** (both found by the review of the pull request). The test: the stop comes through the door, the way back over the bus, and the engine hears the bus first, so now and then the way back stood before the stop and went at once. It failed 1 of 180 here and 2 of 800 at the review; the test now asks the line of the neighbour whether the engine is there, which is answered after the stop was handed out (0 of 200 at the review). The bridge: see Changelog and Design. Three tests hold it without waiting for a time: two in `engine/keeper/tests.rs` hold the lock of the points of the folder, as another program would, so the way back stands where it is wanted, and count the patience on a paused clock; one in `at_the_end.rs` goes through the real bridge. With the look at the neighbours taken out the two were red 6 of 6 (`it was told: ""`, `it went back over the neighbour: WentBack { … written: ["cart.rs"] … }`) and the third 6 of 6 (`it heard: ""`). `cargo test -p ade-bridge` four times in a row: 179 and 414 passed each time.
- The second look of the review at the bridge: a prompt that is a report (the note of a task that ended, the letter of another agent) was answered before the look at the ways back and went through, 5 of 5 through the real bridge. The look now stands before every answer of `keep_files`, also for the way back of the session itself. `engine::keeper::tests::a_neighbour_woken_by_a_task_that_ended_is_told_as_one_that_was_asked`, `…a_going_back_that_has_not_begun_gives_way_to_a_neighbour_a_task_wakes`, `…a_session_a_task_wakes_while_its_own_files_go_back_is_told_too` and `at_the_end::a_neighbour_a_task_wakes_while_the_folder_goes_back_is_told_so_or_nothing_goes_back`: with the early answer back in, three of three red and 3 of 3 red (`it was told: ""`, `it went back over the neighbour`, `it heard: ""`).
- What was left of that race was Б-43, done in 0.13.0: the gap between the two hooks of one prompt, and that the word to the agent of the neighbour is advice, not a bar.
- **`ade-ui` `changes_road::a_commit_of_another_session_is_not_called_ones_own`: the cause was not found.** It failed on the CI of this branch at its first look (`changes_road.rs:196`, `assertion failed: is_drawn(cx, "Committed")`) and once here at its third, in about 150 runs beside the other tests of commits; alone it does not fail. At the last drawing before the failure everything that decides the card was as it should be (the road over, a commit of its own, not of another, one commit made), and a repository read once more with the clock standing still does not take the word away, so the two guesses that were followed are both refuted. The two looks now let the clock of the test pass until the word is drawn, for as long as a hang takes at most, and then name every text on the screen (`wakeups::live_until`); the look that says the other session has done nothing is as it was.
- `ade-ui` `lent_terminal::the_keyboard_stays_in_the_commit_message_when_a_question_ends`: left, the cause was not found. Failed on Linux only, the log of that run is gone. The wait that ran out now says which half was missing, the hook or the word on the screen. Read, not shown: a note of a hook is sent with a limit of five seconds and dropped after it.
- `services_acts.rs` was over 400 lines; the tests of a taken port stand in `services_port.rs`, those of the panel in `services_panel.rs`.
- Seen here under a load of 120 to 240 and not looked into: `cached_panel::the_caret_of_the_commit_message_blinks` (`cached_panel.rs:198`, `draws_the_diff_within(A_BLINK, cx)`) failed 3 of 80 runs beside the tests of commits. This branch does not touch the panel.
- Seen at the review with 29 GiB free and not of this branch: a whole run of `ade-host --test all` gave `183 passed; 10 failed` (`guests` twice, `variants` eight times, waits that ran out; the same tests alone pass), and `raised::who_stops_all_finds_a_queue_that_waits` is red alone 6 of 6 and green in the whole run. Nothing of it was looked into here.
- The two tests of `roles` that were red on `beta` since the small things from before 0.11.0 were merged (`no_view_names_a_size`, `no_view_names_a_curve`) are green again in this release: the width beside a button of a conflict is `space::S6`, the waits of the line of work are `waits::LINE_READS_AGAIN`.
- A weakness that was seen and left: the picture of a variant is taken from whoever answers at its port; when its own server dies in the first moments and another program answers there, the picture is of that program (`a_server_that_does_not_start_says_its_last_line` got a picture that way once, beside a neighbour on the same port).
- A weakness that was seen and left: a hold of `ade-release` lives on in a child between its fork and its start, also in the app, which starts programs all the time. The places that clean wait and look again; a look that takes the lock for itself (`is_held`) can for that moment keep a hold of another program from being taken.

*The parts and their names*

- **A place that was shown stays in sight** (`editor/document/going.rs`). The editor remembers the place it went to, the cursor, how often the text changed, the height of its room, and what it saw at its last look: where the text stood and how high the room was. A room of another height shows the place again: at the next drawing, and one frame after a show or after the number of parts above the text changed (`Document::stands_under`), so the window does not wait for the next thing that draws it. It ends with a hand: a wheel or a press of the mouse in the text (`CodePage::is_touched`), a cursor that moved, a text that changed, or a text that moved while the room kept its height. A text that moved together with the room is the editor pressing it against its end, and ends nothing. The wheel is heard by a listener of its own on the way down to the text; a listener on the body of the page is not asked while the pointer stands over the text.
- **The ways back of a folder are known to every session in it** (`ade-bridge`, `engine/neighbours.rs`, `engine/keeper.rs`). A way back is written down with the session that goes back; a prompt of any session, also one that is only a report, looks at the ways back of the sessions that share its files before it is answered. One that still waits is ended by the prompt and says so to its person (`Another session is at work in this folder…`); one that goes is waited for as long as a way back of the session itself, and after that the agent is told what the agent of the session itself is told (`…Change no file now…`). Whether two folders share their files is asked as the way back asks it, by the root of the repository.
- **`OwnPorts`** (`crates/ade-core/tests/shared/own_ports.rs`): a lender of ports for a test that serves on them. It takes its blocks from the far end of the range, holds the last port of each as the sign for other tests on the Mac, looks at a block as the product does (both addresses of the Mac, bound or answering), and tells the lender of the product that every other block is lent. `Cockpit::use_ports` and the scene of the pictures of variants (`Arc<dyn Ports>`) take it.
- **Apps of the release tests are known to macOS** (`ade-release/tests/all/yard.rs`): kept by what their `Info.plist` and their program say, so the same app is the same folder for every test and every run; only the program is a link, the other files are copies a test may change. A kept app that is not whole is built again. Programs that must be a Mach-O at a path of their own (`running.rs` of `ade-release`, `processes.rs` of `ade-host`) are a copy of the test binary kept for a build: a copy of a system program is not run by macOS, and a hard link has no name of its own.
- **`Cockpit::use_lsof`** beside `use_docker`: who holds a port is asked through it. Without it the window finds `lsof` of the Mac as before.
- **`support::wait_and_tell`** and **`wakeups::live_until`**: waits of the window tests whose failure says what was missing; the second lets the clock of the test pass meanwhile.

**Small things from before 0.11.0** (`super/backlog-small`)

- Б-32, Б-33, Б-34 and the twelve items of Б-37 are closed, each with a test except the script of the update trial. Checked against the code once more for this release.
- `scripts/update-trial.py` packs `usta-host` beside `Usta` in its bundle, looks whether the host runs and refuses to go on without it, as `scripts/as-a-person.py` does. Proven with `python3 -B -m py_compile` and a call without the host; the whole trial runs on a Mac of GitHub (`.github/workflows/update.yml`), no unit test holds the script.
- "Code" in the View menu and "Past versions of the file" were looked at by tests only (`menu::the_editor_opens_from_the_view_menu_as_it_does_by_its_key`, `editor_link::past_versions_is_in_the_tab_and_file_menus`). The menu bar of macOS itself was not looked at by a person.
- The names of the files of a commit no longer lie over each other where the files are not placed by the index: a commit of up to three files. With four files and more the heads fly to the rows of the index as before and no test looks for an overlap there. `docs/screens/pr.gif` is older than the repair.
- A revert stamps the proof of the session it was asked in, no longer of every session of that folder (the second look at this work): a neighbour that already handed its work in stays "checked". A second session that works in the very same folder is told only when the proofs are read again after git changed and the reverted file is one of its own (`aged` in `ade-bridge/src/proofs/read.rs`). Read, not held by a test.
- An install is explained with flags between `pip` and `install` and before `-m`; a pattern in the value of `--features=`, `--rename=`, `-p=` or `--omit=` leaves the card without the sentence.
- The clippy warnings that only Linux shows (`ade-core/src/disk.rs`, `ade-git/tests/all/include_again.rs`) and the tests bound to a container (`open_files`, `/bin/zsh`) were left.

*The parts and their names*

- **Narrow conflict framing (Б-32)**: `CodePage::render` (`crates/ade-ui/src/editor/page.rs`) and `CodePage::in_two` (`crates/ade-ui/src/editor/page/areas.rs`) now call `places_in` before `shows_where_it_goes`. `Document::makes_room` (`crates/ade-ui/src/editor/document/rooms.rs`) skips scroll adjustment when a navigation is pending (`keeps_place = self.going.shows.is_none()`) or when row counts did not change (`(after - before).abs() > f64::EPSILON`). `going.rs` waits until `input_bounds().size.height > px(0.)`, computes the full `site_span`, and positions it via `shows_site` (`bringing.rs`) so both the conflict lines and choice buttons remain visible.
- **Night queue revert detection (Б-37.5)**: `Cockpit::a_person_reverted` stamps `proofs.saved` and refreshes stored proof entries, and `Cockpit::changed_since_night` checks `proof.changed_at > Some(proof.ended_at)` or a `saved` timestamp after `morning.made_at` / `proof.ended_at`. Screen files whose proof is `Tone::Open` before any device check are not flipped to "Not checked" without an actual edit or revert.
- **Merge path reservation (Б-37.6)**: `ade_git::join::reserve::Reserved` was broadened to `pub(crate)` so `parted::merge_here` holds the same reserved-path guard across `git merge` as the join flow, dropping it once the merge command finishes.
- **Workline read backoff (Б-37.8)**: `cockpit/worklines.rs` tracks retry attempts per session in `Worklines::tries` with `waits::LINE_READS_AGAIN` (`5s`, `15s`, `60s`), resetting on success, `forget`, or `is_read_anew`.

**Playbooks for the agents that build Usta** (`cursor/lauren-tan-methods-3619`)

- `.claude/skills/` holds playbooks for whoever works on Usta: `usta-work` routes to `how-usta`, `design-usta`, `build-usta`, `fix-usta`, `review-usta` and `correct-usta`, adapted from the published methods of Lauren Tan. `.claude/rules/easy-path-right.md` and `prove-it.md` are read at the start of every session. `CLAUDE.md` and `AGENTS.md` name them.
- `verify-usta` and the skills of GPUI Kit are as they were. A playbook says to read `verify-usta/SKILL.md`: that skill is not called through the Skill tool.
- Nothing of the product changed with them.

### 0.13.0: islands without a sidebar, phones on a cable, a voice, the open issues (2026-12-31)

What each branch of this release decided, measured and left, as its notes said it. "This branch" is the one named in the heading above the line. A later branch may overrule an earlier one: `super/glass-strip` and the two of motion change what `super/glass-home` and `super/glass-command` say about the sidebar, the heads and what travels; `cursor/b41-walk-leftovers-b26f` does what `super/backlog-walk-leftovers` left about a young stash and a deleted file; the third batch of issues goes on where the install branches stopped. Where that is so, the line says it.

**Home as islands** (`super/glass-home`)

*How it is built*

- **The lay.** `home/lanes.rs`: `Lay::of(room, gap)` says how many lanes lie across, how wide each is and whether the overview has room. `room` is what the centre gives Home (`home::room`), so one rule holds beside the sidebar and without it.
- **One list, three lanes.** The items of Home are still one list in one `Rooms`, so a session that changes its section leaves one place and comes to another and the engine of PR 60 moves it. `Item::lane()` says where an item lies; `Flow::rows` hands the drawn lines out to the lanes. A block that comes or goes across lanes is clipped in each lane by itself; a row that only moves is not drawn twice.
- **A lane is no parent of its islands.** A lane has no element id of its own: its bounds are told by an empty child (`home-lane-…`). With an id on the lane the path of every island would change with its lane, and whatever an island keeps by its path (the turn of its sign, its hover, the motion of its words) would begin anew. `finishing::the_tick_of_a_turn_that_ended_comes_and_then_stands` was red until this.
- **Every item is an island or a capsule.** `home/line.rs`: `island_frame` lays the sheet (`surface::beneath_an_island`, or the warm one), the plate of the pointer and of the press, and the content; `line_frame` is that for a line of one row. The pieces of one collision are one island: `surface::Joint` says which corners and sides a piece has. `Item::room()` is the height of an item and the gap under it.
- **The session island** is `home/row.rs`, the waiting one `home/waiting.rs`, the open question `home/ask.rs`, with the ids, the keys and the acts they had. The answer that folds away has a sheet of its own now (`home/passing.rs`): it lay on the pane before.
- **Capsules.** `home/capsule.rs`: `Head` is a heading as a capsule of `glass.chrome`. `Working` and `Ready` head their lanes while Home has anything to show.
- **The overview** is `home/overview/`. The branches are drawn with the painter of the commits tree: `commits::flowing` and `commits::trunk` use its bend, its dot and its line (`commits/paint.rs`). The wish of the person for the overview is `Frame::overview`: `None` is "as it fits", `Some(false)` is put away where it would fit, `Some(true)` is called where it would not. `Cockpit::toggle_panel` turns it while Home is shown.
- **The centre is bare on Home.** `Slides::between` takes no material there (`surface::bare`), so the islands lie on the glass of the window. The first start and the reading of the history keep the pane of the centre as before.
- **Readability.** `Glass::sheets()` now also lays the plates over a card on the field and the warm sheet on the field, with its rows and its held rows. So the rule that moves the inks and its tests see every sheet Home paints: `every_ink_reads_on_every_island_…` and `every_session_ink_and_every_pill_reads_…` hold 24 plated sheets and 32 warm ones in six looks over four desks. No ink of Black moved by it: `quiet` is `#aeaeae` as before.
- **The warm island beside a card.** On the field a waiting island stands 6 at least (CIE76) from a plain card beside it, over every desk, in six looks and both stops (`warm::what_waits_is_one_warm_sheet_…`).
- **The levels of text on `Clear`.** `pairs::held_apart` moves `soft` until it stands 5 (CIE76) from `text` and from `quiet` and still reads no worse than `quiet`. `warm::the_three_levels_of_text_stay_apart_on_glass` holds it on both stops now; without the rule Graphite stands at 2.4 on `Clear`.

*Where the spec was wrong or was not followed*

- **The widths of the table are widths of a window without the sidebar.** With today's sidebar a window of 1440 leaves Home 1164. So the rule is said in the room Home has: the overview as drawn (400, lanes 372 : 324 : 304) from 1424; 320 wide while three lanes of 264 fit beside it, from 1136; three lanes without it from 984; two while each has 264; else one. Without the sidebar that is the table of the spec at 1440, 1184, 1000 and 880.
- **The overview leaves under 1152, not under 1184** (window without the sidebar), so that a window of 1440 with the sidebar keeps it. `home_islands::beside_the_list_of_sessions_…` holds that.
- **Checks of seven days are not there.** The window holds no history of checks by day. The island shows the last check of every session on Home (`gate_status`), one bar each. A history needs a read of the store.
- **Spend by week and by project is not there.** The island shows the two limits the bar shows and the sum of what the sessions on Home say they cost. The week by project is read from the store only in Settings → Usage.
- **The trunk has a name only when git said one** (`GitView::base`, when all read sessions agree). `main ↑2` of the mock is not drawn: the window does not know what the trunk has that is not pushed. A session whose branch is the trunk is not listed.
- **The first start is not an island of 560.** It keeps the pane it has, whole; the picture shows it.
- **The branch at work has still dashes.** That they run is the motion of a later step.
- **The dots of a working sign do not run on Home.** Each island is a view of its own, and one working agent may wake one view a step (`one_tick::`).

*Decisions taken alone, and what each costs*

- **The overview comes over the lanes by `cmd-j`,** as the spec says, and the same key puts it away in a wide window. Before, `cmd-j` on Home folded the panel of sessions unseen; it no longer does that from Home. `home_islands::the_overview_is_the_panel_of_home_…`; picture `variants/black-home-overview-on-call-1000x800.png`.
- **The field of code leaves Home.** Seen before: faint glyphs left and right of the page that were lit near the pointer and drifted while an agent worked. Not seen any more on Home. No act is lost. Its three tests (`field::`) stand in a session now; `one_tick::home_has_no_background_to_wake_…` and `motion::a_working_agent_breathes_in_its_session_…` say that Home stands still.
- **Away follows under `Ready`, the queue under the sessions that are ready.** On 1440 × 900 without scrolling: three sessions that ended meanwhile and the line of the quiet projects (`after/black-home-away-1440x900.png`); the head of the queue and six tasks with `Add a task` (`after/black-home-queue-1440x900.png`, the schedules begin at the fold).
- **Four islands of a section, then `N more`.** Six islands are 792 high and pushed `N more` out of a window of 900. `pressed_home::the_line_of_more_sessions_lets_go_too` and two tests of `home_keys::` were red with six.
- **A waiting island has no hairline on glass,** as the second step built it; without glass it has the hairline of a card, and the open question the amber one (`variants/*-reduce-transparency.png`).
- **The lines changed are said on a working island too.**
- **The headline names the one that is ready more often:** it has up to three lines in the overview.

*Colours that tell sessions apart*

On an island the colour of a session is in four small flat places: the nine dots, the mark of what its agent does, the pill `Working` and the step under way of its line; and in the overview in the line and the dot of its branch and its pill. It is never a fill of an island, a border or a light. The state is always said by the word of the pill and the shape of the mark as well. Pictures: `after/*-home-1440x900-desk-{white,black,picture}.png`.

*After the review of the pull request*

- **The called overview took no clicks: an island under it answered.** `surface::island(Material::Overlay)` occludes now, so no sheet that covers islands can forget it. `home_islands::the_overview_is_the_panel_of_home_…` clicks through it and stays on Home.
- **Three things were said and held by no test.** Now: `home_overview::the_overview_says_what_the_sessions_of_home_stand_at` (a check that fell is no pass, a row for every branch, each limit once, a cost only when there is one), `home_overview::the_capsule_of_a_lane_says_how_many_it_holds_as_the_sentence_does`, `home_overview::home_lies_on_the_glass_of_the_window_and_its_islands_ask_for_no_frames`. Each was seen red under its mutation. `…folds_after_four` names 4. `an_island_is_as_fresh_as_a_full_redraw_…` held nothing its neighbours do not hold and is gone.
- **How to catch this next time** (the third time a thing said of the look had no test; not built here, an hour did not do it): every line of `## Changelog` in a note of a branch ends with the name of the test that holds it, and a test of `ade-core` beside `feature_map` fails when such a name is no `fn` under `crates/`. A line without a test says `no test:` and why, and review reads only those.
- **Not done of what the review asked:** what ended meanwhile is not moved above the lanes in a window of 880 (it stands under `Ready`, at the fold); the wide form of the tasks of the queue (`Leaf::Annotated` in `home/queue/`) is dead code and still there; the names and conditions of the tasks of the queue are still cut in a lane; the property of the clock of PR 60, "it goes on when its first listener left the screen", is held by no test since the field left Home; an empty lane keeps its room, so that an island that comes moves no other lane.

*Known*

- Over a black desktop in the dark look the window is still dark with coloured marks and the dark slab of the sidebar; that goes with the step that takes the sidebar away.
- Not seen by anybody: the real blurred window.
- One long line (a commit sent nowhere, the name of a task of the queue) is cut in a narrow lane; its whole text is in its label for the screen reader.
- An empty lane keeps its capsule and its room.
- The head band of 52 above the lanes is empty while the sidebar is shown: the strip of a later step stands there.
- A task of the queue leaves room at its right for the buttons of the pointer, so its name is cut earlier than the island is wide.

*Words for a reader of Kazakh (Б-12)*

`home`: `limits` «Лимиттер», `overview` «Шолу», `branches` «Тармақтар», `branches_into` «{base} тармағына баратын тармақтар», `checks` «Тексерулер», `checks_told` «{all} ішінен {passed} өтті», `spend` «Шығын», `spent_by_these` «Осы сессияларға ≈ ${dollars}».

**The command island** (`super/glass-command`)

*How it is built*

- **The island of Home** is `home/command.rs`. `island(cockpit, gap, …)` lays a capsule of `glass.chrome` (`surface::capsule`) under the scrolled lanes; `Home` places it with one line. Where it stands and whether it has grown is kept in an entity of the window's keyed state (`Stood`), named to the rest of the app by a global that holds it weakly: when Home is not drawn the state is gone, and `command::stands(cx)` says `None`. So the palette knows without asking the shell whether there is an island to grow out of.
- **The palette is its own layer.** The kit's dialog still holds what makes it modal (the trap of the keyboard, `Escape`, `has_active_dialog`), but its surface is empty and has no size. The palette draws one layer over the whole window (`command_palette/grown.rs`, `deferred(anchored())`): the scrim (`ground.scrim`, which takes every click beside the sheet) and the sheet, `surface::island(Material::Overlay)`.
- **Its motion.** `Comes` remembers where it came from (`from`: the bounds of the island, or nothing), when (`since`: nothing when a key called it) and when it began to leave. From the island: left, top, width, height and the radius go from the island to the place of rest over `OPENS` on the curve `Edge::shown` (no overshoot), and back over `LEAVES`; a turn half way goes on from where it is (`turned_at`). Without an island: 8 from above and the ink over `BASE`. The scrim comes and goes over `BASE`. Frames are asked for only while it is on its way.
- **Its height** is the height of what it holds. The sheet measures it while it moves (`tall`), so the growth ends at the height of this very list; at rest the sheet has no height of its own and follows the list.
- **The door to a new session** is `foot::foot`: the note of the palette at the left, the door at the right. `Palette::tells` closes the palette and opens `new_session::open_with` with what stands in the field. `cmd-enter` is caught on the sheet.
- **The centre is bare for a session.** `Shell::render` gives `Slides::between` no material while chats are shown (`is_bare`), as Home has it since step three. `SessionView` paints its own sheets in normal flow, so nothing waits a frame for a measured height: `island::on_its_sheet` lays the chat on `surface::rimmed_at(Material::Pane, seam, …)` (`ids::ISLAND_CHAT`), and `island::island_of_the_field` lays the box on `surface::beneath_a_field` (`ids::ISLAND_COMPOSER`, its sheet `ids::ISLAND_FIELD`) under a gap of `island::gap(window)`.
- **The field of code went into the chat.** The shell still says where its zones lie, but hands them to the session (`SessionView::lies_beside`), which draws `field::field` between its sheet and its text. Drawn by the shell it would lie under the dense sheet of the chat. It stops above the foot of the chat (`foot_of_the_chat`), not above the island.
- **`foot_height()` is the foot of the chat, the gap and the island together,** as before it was everything under the feed; `settling`, `arrivals` and `covered_since` read it unchanged.
- **Where the session lies.** `island::Lies`: `OnTheWindow` in the centre, `InAnIsland` when the chat stands in the panel beside the code (`shows_the_chat_aside`). In an island it keeps the box at its foot, with the top hairline, as before (`composer::Stands::Aside`).
- **The seam.** `surface::Seam`: beside another chat each chat rounds only its outer corners and has no hairline at the seam; the chat behind (`stands_behind`) paints its own sheet too.
- **The question below.** `island::looks_for_what_is_asked` finds, once a frame, the last item that waits for the person; when it is a question that is answered here, `SessionView::stands_below(card)` is true. The row of the feed then draws nothing (`render_item`), and the island draws `cards::question(…, cards::Stands::Below, …)`: the same card with the same ids, keys, guard and focus handles, without its own slip. The island holds the card itself (`hold`, `wake_until_ready`), because a row of the feed that is out of sight is never drawn. The sheet under it is `surface::beneath_what_waits(ids::WAITING_CARD, radius::PANE, true, cx)`.
- **Its motion is the motion of a card that arrives.** `arrivals::opened` (`MotionReveal` over `OPENS`, `Edge::shown`, still at once under Reduce motion) wraps the question in the island as it wrapped the card in the feed. The island grows, the chat is `flex_1` above it and gives way. Its height is measured into `arrivals.tall`, so when the answer comes `close_slip` folds a ghost of that height into the answered line in the feed, with the engine that folded the card in place.
- **Sight and reach.** A question that stands below is always seen (`sights`), and `reach` gives it the keyboard without scrolling the feed.
- **The field keeps its place to the pixel.** Without its top hairline the box in the island has one pixel more above it (`composer::on_an_island`), so its middle lies where it lay.
- **A foot with nothing in it paints nothing.** When the window is short and a card folds the box, the line of the state is given away; the foot of the chat was then 8 high and its fill poked out of the round corner of the sheet.

- **The limit.** `tokens::island::CHAT_KEEPS` is a third. While a question stands on it, the island (with its gap) has `max_h(relative(1 - CHAT_KEEPS))` of the session view and may shrink; the chat is `flex_1` above it. No measured height, so no frame of waiting.
- **What scrolls.** `island::question` lays the whole card of the question (its title, answers and `Answer in terminal`) into `ids::ISLAND_ASKED` (`island-asked`), `overflow_y_scroll` on `Beside.rolls`, with the kit's scrollbar. The row of the box and the side talk are `flex_none` under it.
- **Sight.** `island::Part` is `Answer(n)` or `Acts`. `follows_the_keyboard` looks once a frame which part has the keyboard (`cards/below.rs::part_with_the_keyboard`) and, when it changed, asks for it (`bring_into_sight`); a digit asks for the answer it names. Every answer and the row of acts carries a canvas (`sight_of`) that, when it is the one asked for, moves the scroll by `focus::overshoot`, clamped to what the handle can scroll. While the question still grows the wish is kept, so the answer is followed to the end of the growth.
- **The guard.** A card that moved rests a third of a second before it takes an answer (`cards/rest.rs`). The wheel inside the island moves the card, so it rests, as a card in the feed does. A scroll that a key caused carries the guard along (`Rest::carried`): the person moved it, nothing moved under a hand, and `Enter` right after an arrow answers.
- **The fold of a tall question.** `arrivals::seen_tall` keeps the height the fold starts from no taller than the part of the question that was seen, so the ghost in the feed is not taller than the island was.
- **Arrows from the box.** `composer_keys::bound` asks `cards/below.rs::goes_to_the_answers` before the recall. It answers only while a question stands on the island (`Beside.asked`), the text of the box is empty and no reply is on its way; then, without choosing, it takes the last or the first answer and gives it the keyboard. The keys inside the card are the old ones (`question_key`).
- **The hint.** `composer::keys_of_the_answers` puts `say::composer::arrows_and_enter()` (`ids::COMPOSER_ANSWER_KEYS`, `composer-answer-keys`) at the right of the line of the box while exactly that condition holds.
- **The click.** The row of the box in the island (margins and lower rim are part of it) has the mouse-down of the box (`SessionView::leans_into_the_box`). Under a question only that row has it: a click on an answer must leave the keyboard where it is.
- **The edge.** `composer::edge_of` gives `theme.ring` for a box with the keyboard under a card too; without the keyboard `theme.border` as before. That is the hairline of the island alone, the top line of the box under a question and the top line of the box beside the code.
- **The keys of the island of Home.** `command::typed` answers only while `Stood.focus` itself has the keyboard, so `Enter` on the arrow is the arrow's. The keyboard on the island is its hairline in `theme.ring` (`focus_visible`), as on the island of the message box.
- **The kept task.** `new_session::open_adding` (in `new_session/written.rs`, with `Written`) puts the words after what the form kept, or alone into an empty form, and leaves a linked issue as it is. `open_with`, which replaces, is the demo's.
- **A palette on its way out** stops `Confirm` and every key at its sheet (`Shown.leaves`); the kit dispatches an action before the keys, so both are stopped.

*Readability*

The island of Home is `glass.chrome` on the field, as a capsule of a lane is; the palette is `glass.overlay`, opaque, which is `ground.popover`, the fill it had. Both are held by the pairs and sheets the earlier steps test.

No new composite: the island of the box is `glass.chrome` on the field (the sidebar is that), the island of the question is `glass.card_lit` on the field (the waiting island of Home is that). Both are in `Glass::sheets()` (`plain`, `lit`, `lit_rows`). The kit's hover of the buttons in the box is `ground.hover`, opaque, as on the pane.

*Where the spec was wrong or was not followed*

- **"The list comes after" (`WORDS_WAIT` 90, `WORDS_COME` 170).** The list of the palette is the kit's `Command`, field and rows in one element; the rows cannot be faded apart from the field. The sheet uncovers them as it grows.
- **`glass.scrim`** does not exist in the looks; the scrim is `ground.scrim`, as it was under the kit's dialog.
- **`PALETTE` 640 × 476.** The palette is as high as its list, 420 for the rows at most, and stands a tenth of the window from the top, where it stood. The mock puts it at a sixth.
- **The mock keeps `⌘K` and the arrow in the field of the open palette.** The kit's field takes nothing at its right end. The door to a new session is a line at the foot of the palette instead, and only once something is written.
- **"The command island at the bottom" of the first start** is not built: the first start keeps its page, as the third step left it.
- **The tip line under the island** belongs to the step that takes the sidebar away.
- **"The composer grows upward into the question (… the one light of the screen under it)".** There is no light since step two; the question lies on the warm sheet.
- **`COMPOSER` 104 and `QUESTION` 286 high** are not tokens: the island is as high as its content; it grows with the lines of the message and with the answers.
- **The mock lays the content of the island from its left edge.** The box and the question keep the column of the text of the chat (`sheet.row`), so the margin of the chat goes on through the island.
- **The mock draws a head line "Biometrics asks … Waits 8 m" and plates under the answers.** The question in the island is the card as it was: its title, its answers with the hover they had, the sign and the hour in the margin.
- **"Composer into question … lamp `LAMP_TURNS`"**: no lamp.

*Decisions taken alone, and what each costs*

- **The field of the island holds no text of its own.** The first letter typed on it opens the palette with that letter in it, and the palette's field goes on. One field, not two that must agree.
- **"Tell an agent" is the form of a new session, filled in.** No new thing is sent to an agent: the person sees the task, the project and the agent, and presses `Start`. The arrow of the island at rest is `New session`, the door it already had in the sidebar.
- **The palette grows out of the island wherever the pointer called it on Home,** from `Search` in the sidebar too. There is one command island.
- **`Escape` does not shrink it.** What a key calls and sends away is there and gone in one frame (the rule of PR 60, `palette_comes::from_the_keyboard_…`). Only a click beside it lets it go back into the island.
- **While the palette is open the island is not drawn,** so no second field stands under the scrim.
- **The island does not float over the lanes.** It has a row of its own under them; the lanes scroll above it. A sheet of thin glass over islands would show them through.
- **The island grows; the going back is a fold in the chat.** When the answer comes the island is the box again in the same frame, and the question folds into its line at the end of the feed (a ghost of the card, in the time the card always took to fold). Seen in a film: the ghost stands about where the island's question stood. A shrinking island would have kept the box away from the person for a third of a second.
- **Only the last thing that waits stands below, and only a question.** A second open question above it stays a card in the feed until the last is answered.
- **A question keeps its card in the chat behind another chat and beside the code.** There is no island there.
- **The keyboard is not given to the question by itself,** and a digit typed in the box is a letter: an answer cannot be taken back, and the person types into this very box. From an empty box the arrows go to the answers (decided after the review).
- **Queued messages and the line of the state stay at the foot of the chat,** the strip of variants too; the side talk goes with the box into the island.
- **While a reply is sent and not yet confirmed the island stays warm.**

- **The chat keeps a third, the question two thirds.** In the smallest window (880 × 640) a third is the head of the chat and four lines of what the agent said just before it asked, and the question of the demo (a title of two lines, three answers with their explanations, `Answer in terminal`, the box) stands whole exactly as it did before the limit: it needs 381 of the 399 the island may take. Two fifths, tried first, cut `Answer in terminal` off there. At 1440 × 900 the island may be 565 high: six answers with explanations stand whole. Cost: a question that needed between two thirds and the whole of the middle now scrolls; in a window of 880 with the sidebar and the panel both open the feed keeps 54 px, two lines.
- **The whole question scrolls, not only the answers.** A long title would otherwise squeeze the answers out. Cost: with the last answer in sight the title may be out of it.
- **A letter on an answer belongs to the box.** `cards/below.rs::takes_a_letter_back` puts it after what the box holds and gives the box the keyboard; a digit stays the answer's. Cost: a person cannot reach an answer by typing its first letter.
- **`up` goes to the last answer, `down` to the first.** The answers lie above the box, so `up` reaches the nearest one, and `down` begins at the top as a menu does; inside the card the arrows go round as before.
- **The answers win over the recall of the last message,** only while a question stands on the island and the box is empty. Cost: an earlier message cannot be brought back with `up` until the question is answered. Under a request for a permission, a plan or a question that stays a card in the chat, `up` recalls as before (`question_keys::under_a_request_in_the_chat_the_arrow_up_recalls_as_before`).
- **`Enter` in a box with text does what it did:** while a card is open nothing is sent and the words stay (`SendBlock::CardOpen`); it is never an answer.
- **The hint `↑↓ · Enter` is shown,** muted, at the right of `Answer above first`, only while the arrows really go to the answers. It is the same in the three tongues.
- **A key that scrolls does not make the card rest again; the wheel does.**
- **The island shows a scrollbar of the kit** while it is scrolled or pointed at, as the feed does.
- **`SessionView::shows_card` is public** for the test of "a question below counts as seen".
- **Words from the palette stand after a kept task,** two lines below it. The other ways (ask; refuse the door) cost a question or a dead key. Cost: a person who wanted only the new words has the old task above them and deletes it.

*Held by no test*

- no test: the door `New session with these words` is not offered after a sign of the palette (`>`, `%`, `:`) — the window of the tests has no project folder, so its palette reads no signs; `is_said` is the condition the search of conversations has used since 0.6.1.
- no test: the window cannot be dragged by its head while the palette is open — read from the code, as the review did; the kit's dimming was a drag area, the layer of the palette is not.
- no test: the field of code stops above the foot of the chat (`island::field_beside` passes `foot_of_the_chat`) — the field paints letters on a canvas and a window test sees quads only; `field::no_line_of_code_is_cut_by_the_head_or_the_foot` holds the cut for a foot it is given, nothing holds that the chat gives its own.
- no test: the answer the keyboard went to is followed while the island still grows (`Sight.still_grows`) — the growth cannot be told apart from the scroll in a window test without a clock of frames; that the following ends is held by `composer_blocked::an_enter_that_answered_never_sends_the_draft_too`, which hung while it did not.
- no test: the scrollbar of the island — it is the kit's own.

*For the step that takes the sidebar away*

The two doors of the sidebar that the island stands in for, by id and by act:

| Sidebar today | The island |
| - | - |
| `Search`: `ids::SIDEBAR_SEARCH` (`sidebar-search`), `command_palette::open`, the caps of `OpenPalette` | the field `ids::HOME_COMMAND` (`home-command`): a click or `Enter` calls `command_palette::open`, a letter `command_palette::open_asking` with that letter; the caps of `OpenPalette` stand in it. The action `OpenPalette` (`cmd-k`, `cmd-p`, `cmd-shift-p`) and the menu are untouched |
| `New session`: `ids::SIDEBAR_NEW_SESSION` (`sidebar-new-session`), `new_session::open(cockpit, None, …)`, the hint of `NewSession` | the arrow `ids::HOME_COMMAND_SEND` (`home-command-send`): `new_session::open(cockpit, None, …)`; and with words in the palette `ids::PALETTE_TELL` (`palette-tell`) or `cmd-enter`: `new_session::open_with(cockpit, None, words, …)`. The action `NewSession` (`cmd-n`) is untouched |

What that step has to carry over:

- The island stands on Home only. In a session `Search` and `New session` have no door for the pointer but the sidebar; the strip must bring one (the search capsule, `+` at the end of the pills).
- The palette grows out of the island wherever it was called from on Home: `command::stands(cx)` is all it asks. A capsule of the strip that calls `command_palette::open` gets the same growth for nothing.
- Tests that press the rows of the sidebar and must be restated there: `palette_comes::on_home_the_pointer_lets_the_palette_grow_out_of_the_island` (second half), `palette_comes::in_a_session_the_palette_settles_from_just_above`, `palette_comes::with_reduced_motion_…`, `palette_comes::a_click_on_the_palette_or_beside_it_reaches_nothing_beneath` (it uses `sidebar-new-session` as the thing beneath), `palette::the_search_row_opens_the_palette_and_what_is_first_is_what_enter_opens`, and `support::keys::onto_the_search_row`.
- The keyboard goes back to where it was when the palette closes; the search row keeps a focus handle for that (`Sidebar.finder`), the island its own (`Stood.focus`).

*Full check on a Mac (30 December 2026)*

`./scripts/check.sh` on `b6c6b6b4b`: fmt, clippy, clippy-driver, smoke and sharp green; 6797 tests passed. Two failures also fail alone on `origin/beta` with the same words (`ade-git` `left_locks::a_lock_of_a_git_that_lives_is_left_to_it`, `ade-ui` `git_servers::a_host_with_a_typing_mistake_is_not_kept_either`); not of this branch. Focused Linux run of the slice: 45 of `command_island::` `palette_comes::` `composer_island::` `question_below::` `question_keys::` `second_chances::` green; `SMOKE_OK`. Stills under `/opt/cursor/artifacts/glass-command-proof/`. Ready to merge; the owner merges.

*Review of the bus and bridge repair (30 December 2026)*

Independent review of commit `222b97223` found no required findings. The fix is sound to merge after a green full check. Left optional and can wait: the window still applies its own bus copies a second time (a brief Failed beside a live agent); an older-stamp title, mode or effort change is answered away; `holds_the_bridge` parks both tokio workers and remains a load flake risk for tests.

`origin/beta` with the wrap-up of the backlog is merged in. Linux clippy of `ade-core` free_space needed a platform split for `f_bavail` (already `u64` on Linux, `u32` on macOS).

*The test that was red in the pull request*

`second_chances::a_conversation_that_is_gone_can_be_begun_anew` timed out once on GitHub in its last wait (`the message to go`). It is no fault of this branch: the message box took the words and put them into the queue as it must; the queue never went, because the window and the bridge disagreed about the session for ever. The same test went red the same way on `origin/beta` (1 of 1800 copies under load, the window deaf to a Claude Code that had begun); on this branch 0 of 1260 by load alone. Two orders do it, both built as seams of a test and red without luck on `beta` and here:

- **The window overwrites what the bridge heard, and the bridge keeps silent.** The window takes every copy of a session from the bus as it comes, its own too. A change of the window made before it read the bridge's `SessionStart` copy, but put on the bus after it, comes back to the window after that copy and takes `heard_at` away again. The bridge got the same change, and `Live::learn` dropped it as late when it carried the same millisecond as the bridge's own stamp (`<=`), so nobody said how the session stands. The window stayed at `Goes when Claude Code is ready`. Seam: `Stage::hears_claude_begin` lets the bridge hear Claude Code while the window does not look, then the window changes the effort with its clock held at the bridge's stamp.
- **The bridge learns of an end after the window began anew.** The stamp of the bridge is the time it worked a copy off, the stamp of the window the time it made one. A bridge that was kept busy stamped the end later than the window had stamped `Start again`, and dropped the new beginning as late; the next `SessionStart` then left the session ended, and the window was given `Failed` with the notice of the gone conversation beside a running agent, whose queue never goes. `run_again` of a running agent (ended, then resumed in one millisecond) lost its second copy the same way on every run and was saved only by the copy the window makes when the terminal is attached. Seam: `Stage::holds_the_bridge` keeps both threads of the bridge busy from the resume to the message.

What was changed, all in the bridge and the bus, nothing in the window:

- `EventBus::not_heard_by(&queue)` gives a bus whose words that queue does not hear (the mark the crossing to the host already had). The engine speaks through it, so a room no longer takes what the bridge said itself for a word of the window. Before, its own older `Failed` could end a session that the window had begun anew, because an end is never late.
- `Live::learn`: a copy that ends a session or brings it back to life is never late, since only the window does either and its copies come in order. A copy with the very stamp of the bridge is merged, not dropped: the merge keeps what the bridge knows anyway. A copy that is older and says something else is answered with how the session stands, so the window is never left with a copy the bridge refused.

Tests: `second_chances::a_message_goes_to_a_conversation_begun_anew_before_the_bridge_heard_of_its_end`, `second_chances::a_change_made_as_claude_code_begins_does_not_hold_a_message_back`, four in `ade-bridge` `ended::` (begun anew though learned late, its own word of an end, a change in the same millisecond, an older copy is answered), `ade-core` `bus::a_queue_does_not_hear_its_owner_and_everybody_else_does`. The last wait of the test that was red now says how the session stood (`Desk::stands`, `mac::until_told`).

Left as it is: for a moment the window may still show an ended session beside the agent it has just started (the bridge's older word comes first, the newer one right after). A copy of the window that is older than the bridge's stamp and changes a title, a mode or an effort is still lost, now with an answer that puts the window right at once. The window still takes its own copies from the bus a second time.

Not checked: the whole `cargo test -p ade-ui` after the repair (the modules `second_chances::`, `failures::`, `question_keys::`, `question_below::`, `composer_`, `cards_`, `command_island::`, `palette_comes::`, `whole` were run, and all of `ade-core`, `ade-bridge`, `ade-host`). The one red run on GitHub left only its last line, so which of the two orders it was is not known.

Seen beside, not looked into: once in 50 runs under load the first of the two new tests did not find its message in the queue in the frame right after it was written; 60 further runs with the state printed did not show it again. The test now waits for the row and says how the session stands if it never comes. With 60 to 100 copies of the test binary at once at background priority, 11 of 660 copies never saw their first agent print a word (`claude to be heard: heard at None, on the screen ""`); with 64 threads in one process `queue_form::` timed out in 2 of 6 rounds (`the project to be shown`), on the code of this branch before the repair.

*Known*

- No scene of the demo starts a new session, so the form filled from the palette is held by a test (`command_island::the_send_of_the_island_and_the_words_…`), not by a picture.
- At the very first frames of the growth the sheet is the opaque fill of what covers islands, not the thin glass of the island: it must not show the lanes through.
- The palette asks the toolkit for two frames right after it opens, by a key too. They are the kit's `Command`, which measures its rows; nothing moves in them.
- **There is more warm on the screen.** The sheet of a question is as wide as the chat now: in a window of 1440 without the panel about 1200 × 300 of even warm, where the card in the feed was as wide as the text. To be shown to the owner.
- In the light looks the line of the state at the foot of the chat lies on the opaque page while the sheet is 95 %: over a dark desk the band is seen more than before, because the foot now ends in a round corner above a gap.
- On 880 × 640 the island of Home takes 60 of the height of the lanes: the second session that waits begins lower than it did.
- No scene of the demo asks a question too tall for its island. The pictures `*-question-tall-*` were taken with six answers patched into the demo for the shot and not committed.
- With a mark of the choice (after an arrow) a long answer has less room and may wrap one line more.
- Not seen by anybody: the real blurred window.
- In the light looks the foot of the chat (the line of the state) is the opaque page while the sheet is 95 %: over a dark desk a faint band is seen. It was so since step one, under the whole foot.
- No scene of the demo asks a question with several answers: there is no picture of it; `question_below::several_answers_are_given_in_the_island_too` holds it.
- A click in the 4 points between the shelf of files and the text of the box puts the cursor at the start of the text. It was so before; the test `shelf::a_picture_on_the_clipboard_is_pasted_as_a_file` clicks one pixel beside it.
- When the history is shut (`fault::alone`) the field of code beside it no longer stops above a foot: there is no session view there.

*Words for a reader of Kazakh (Б-12)*

`home`: `command` «Іздеу, команда орындау немесе агентке тапсыру». `commands`: `new_session_with_these_words` «Осы сөздермен жаңа сессия». `composer`: `arrows_and_enter` «↑↓ · Enter», the same in the three tongues.

**Navigation without the sidebar** (`super/glass-strip`)

*How it is built*

- **The strip** is `strip/`: `mod.rs` the view (cached, as tall as `size::HEAD`), `doors.rs` its capsules and doors, `pills.rs` the pills, `lay.rs` the arithmetic of the room (pure, three tests of its own). Sizes are `tokens/strip.rs`. A door is `surface::chrome_row` in a `surface::capsule`; each has a focus handle of its own, so `Tab` walks them in the order they are read.
- **The room of the pills is measured, not guessed.** An empty canvas over the middle of the strip tells its width after the frame; `Lay::of` gives every pill the same room for its name (`Names`, the engine of short names, cuts them), or none, or folds the last ones. The chosen pill is never folded.
- **The plate** is `motion::Plate<P>`, taken out of `sidebar/moves.rs`, which uses it too: one engine for the plate of a list and of the pills.
- **The frame** (`cockpit/frame.rs`) has two parts, the panel and the second chat; `Lead::Sidebar`, the sidebar's width and its part of `fit()` are gone. `projects_open` is a state of the frame that is not kept over a restart.
- **The list of projects** is the module `sidebar/` without its head, its navigation rows, its tip and its floor: `Sidebar::lines` lists by project (`cockpit::groups::by_project`), `foot.rs` holds Commits, Files and Settings. `shell/projects.rs` lays it as `Material::Overlay` over a scrim that swallows the click, hands the keyboard to it and back, and closes it when the page turns. The module keeps its name: its rows, its rooms and its keys are the sidebar's own.
- **Commits and Files** are `PanelTab::Commits` and `PanelTab::Files`. `panel/trees.rs` owns the two trees (`Trees`), which the shell hands to the panel, to the panel in its own window, to the bar and to the strip. Without a session the panel is these two tabs alone (`Panel::alone_with_the_project`), and `Cockpit::has_the_project_beside` asks the frame for it.
- **The heads.** The islands begin right under the strip (`Around.top` is 0). Board, Variants and Code keep the head of a page inside the island; Settings and the page of a project keep a running head over their text.
- **Missed updates** are `bar::What::Missed`; `Facts::must_be_told` brings the bar.
- **The lifted absence.** `Item::tells_the_absence` picks the section `Away` out of the lanes where they are fewer than three, and Home draws it above them in rooms of its own (`ids::HOME_AWAY_ROOMS`).
- **The reason of a task** is measured with `Script::words` in the room of its lane, as the request of a waiting island is; `home::BESIDE_A_TASK` is what a line of the queue takes beside its words.
- **Removed as unreachable:** the wide forms of a task, a schedule and an ended task (`Leaf::Annotated` in `home/queue/`), with four tokens and one id nothing drew.

*The sidebar: every act and where it is now*

| Act in the sidebar | Where now | Held by |
| - | - | - |
| Home row | the eagle of the strip, `cmd-shift-h` | `strip::the_doors_of_the_strip_lead_home_to_the_search_and_to_a_new_session` |
| Search row | the glass of the strip, `cmd-k` | the same |
| New session row | `+` after the pills, `cmd-n` | the same |
| `N need you` in the head | the capsule of the strip, `cmd-shift-a` | `strip::who_needs_the_person_is_counted_in_the_strip_and_one_click_goes_there` |
| Hide and show the sidebar, `cmd-b` | `cmd-b` and `Projects` open and close the list of projects | `projects_keys::cmd_b_calls_the_projects_with_the_keyboard_in_them_and_escape_gives_it_back` |
| Groups Pinned, Needs you, Working | the pills in that order; the lanes of Home | `strip_pills::every_session_has_a_pill_in_the_order_of_the_list_and_the_pinned_one_first` |
| A row: sign, name, what now, steps | the pill (sign, name, dot) with the rest in its tooltip; the island of Home; the row of the list of projects | `strip_pills::a_pill_says_its_session_by_a_sign_a_name_and_a_dot_when_it_waits`, `row_tooltip::the_tooltip_of_a_pill_says_what_its_session_says_now`, `look::a_row_of_the_projects_takes_two_lines_and_a_pill_one` |
| Click a row | click a pill; click a row of the list | `strip_pills::a_click_on_a_pill_opens_its_session_and_alt_opens_it_beside`, `projects_keys::a_click_on_a_pill_or_on_a_row_leaves_the_keyboard_where_it_was` |
| `alt` and a click: open beside | the same on a pill and on a row of the list; `Open beside` in the menu of an island | `strip_pills::a_click_on_a_pill_opens_its_session_and_alt_opens_it_beside` |
| Carry a row onto the chat | carry a pill | `strip_pills::a_pill_carried_onto_the_chat_opens_its_session_beside`, `two_sessions_hands::a_row_carried_to_the_right_half_of_the_chat_opens_there` |
| The menu of a session: right click, dots, menu key | right click and `shift-f10` on a pill; right click, dots and menu key on a row of the list and on an island | `strip_pills::a_right_click_on_a_pill_opens_the_menu_of_its_session`, `projects_keys::the_menu_of_a_session_opens_from_the_keyboard`, `sessions_manage::the_more_button_opens_the_menu_without_opening_the_row` |
| Rename, pin, archive, delete, end, resume | the same menu | `sessions_manage::` (seven tests), `projects::an_ended_session_is_read_from_home_and_resumed_only_by_its_button` |
| `ctrl-tab`, `cmd-shift-]`, `cmd-1` to `cmd-9` | unchanged, over the pills | `keys::keys_step_through_the_sessions_in_the_order_of_the_strip` |
| The plate that glides | under the pills | `strip_pills::a_plate_lies_under_the_open_pill_and_glides_to_the_next` |
| Rows that travel | a pill travels to its new place, built with the step of motion | `strip_order::a_session_that_asks_travels_to_its_new_place_when_no_hand_is_near` |
| Order held under the pointer and with `cmd` | the same for the pills | `strip_order::nothing_changes_its_place_under_the_pointer`, `strip_order::a_pointer_left_over_the_list_holds_it_for_five_seconds_only`, `strip_order::the_numbers_mean_the_same_as_long_as_command_is_held` |
| One stop of `Tab`, arrows, Enter | pills: left and right; the list of projects: up, down, left, right, Enter | `strip_pills::the_pills_are_one_stop_of_the_keyboard_and_left_and_right_walk_them`, `projects_keys::the_list_is_one_stop_however_long_it_is` |
| A project row, its menu, `+`, fold a project | the list of projects | `look::a_quiet_project_opens_its_page_from_the_projects`, `projects::projects_are_registered_once_reordered_and_removed_with_their_sessions`, `projects_keys::right_opens_a_project_with_a_session_further` |
| `N earlier`, `Archived`, `Show more` | the list of projects | `sessions_manage::earlier_sessions_unfold_from_the_store_a_page_at_a_time`, `sessions_manage::an_archived_session_waits_on_its_own_line_and_comes_back`, `projects_keys::earlier_sessions_unfold_and_open_from_the_keyboard` |
| Quiet projects | the list of projects | `projects_quiet::projects_without_sessions_are_one_line_beside_somebody`, `projects_quiet::the_keyboard_unfolds_the_quiet_projects_and_folds_them` |
| The floor Commits | the tab `Commits` of the right island | `commits::the_history_of_the_open_project_stands_in_the_right_island`, `commits_floor::the_command_puts_the_tree_away_and_brings_it_with_the_keyboard` |
| The floor Files, `Files`, `New file` | the tab `Files` | `files_tree::the_commands_bring_the_files_beside_from_any_tab` |
| Fold the floor, drag its border | gone: a tab has the whole island | `commits_floor::the_tree_has_the_whole_island_under_its_head` |
| The queue line | a line of the overview of Home | `queue::the_tasks_of_the_queue_stand_on_home_in_their_order` |
| Missed updates at the foot | a cell of the status bar | `window_feed::a_window_that_falls_behind_says_how_much_it_missed` |
| Settings at the foot | the foot of the list of projects, `cmd-,` | `projects_keys::the_foot_of_the_projects_leads_to_the_settings_and_a_click_beside_sends_them_away` |
| The update sign beside Settings | a door beside the eagle of the strip, which takes the update | `update::look::a_hidden_bar_leaves_the_feather_beside_the_eagle_and_it_leads_to_the_update` |
| The tip line | a line at the foot of Home | `tips::one_hint_at_a_time_and_each_only_once` |
| The limits at the foot | the capsule of the strip, the overview; the bar where the strip has no room or a limit is nearly spent | `strip::the_strip_gives_way_by_the_width_of_the_window` |
| Drag the edge of the sidebar | gone with the column | nothing is left to hold |

*Where the spec was wrong or was not followed*

- **The least window is not 880 by 640 any more.** The strip stands above the islands and costs 44 of height. At 640 the first conflict of a merge and the first message of a chat did not fit. It was 880 by 684 on this branch; the lower heads of the step of motion made it 880 by 678.
- **An island of Home is not carried.** The spec says "drag a pill or an island". On Home no chat is in sight to carry onto; the menu of an island has `Open beside`.
- **Rows did not travel in the strip on this branch.** Since the step of motion a pill that changes its place travels there.
- **The sign of a pill runs** while its session works on Б-47 (`signal::own_running`); with Reduce motion the strip asks for no frames (`strip::the_strip_at_rest_asks_for_no_frames_when_motion_is_reduced`).
- **The tip line is at the foot of Home:** `home::tip_line` is one function.
- **The search and the new session have no rows any more** that the fourth step could replace: its doors on Home (`home-command`, `home-command-send`) come beside the glass and the `+` of the strip. Its tests that press `sidebar-search` and `sidebar-new-session` press `strip-search` and `strip-new-session` here; `Sidebar.finder` of its note is `Strip::stop(Door::Search)`.
- **The popover has its rows "as they are", but lists by project only.** The groups Needs you and Working of the sidebar would say twice what the pills and Home say.

*Decisions taken alone, and what each costs*

- **Names come as room comes** (decided by the lead after the review): the open pill first, then whole names, then shared room, then the first pills alone. The rule that all pills are named or none is gone, and so is the rule that under 1184 the pills are signs.
- **`N need you` is always there when somebody waits,** on Home and with the bar too. Cost: on Home it says what the sentence says.
- **Without a session the right island is only the commits and the files.** `cmd-j` on Home still turns the overview while the island is away; with the island in sight it puts the island away.
- **The commit reader always takes the middle.** Before, in a wide window, it stood beside the chat. Now the tree stays in the right island and the commit is read in place of the chat until Escape.
- **The feather sits on the eagle only without the bar.** One sign at a time.
- **The list of projects swallows the click that closes it.** A click beside it does nothing else.
- **A toast in a session.** Before, the row of the sidebar said what a session waits for and no toast came while the list was in sight. A pill has no room for it.
- **The project leads the reason of a task of the queue** (`harbor_app · next, when a place is free`) and the name has its line alone. Cost: a line of the queue is one text line taller where the two do not fit into one.
- **The page head band is gone for Settings and the page of a project,** which keep a running head; the heads of Board, Variants and Code stand inside the island.

*Tests seen red*

Each by taking the thing away in the source and running the test, then putting it back.

| Taken away | Red |
| - | - |
| the door of Home does nothing | `strip::the_doors_of_the_strip_lead_home_to_the_search_and_to_a_new_session` (Session, not Home) |
| the count of the capsule is one at most | `strip::who_needs_the_person_is_counted_in_the_strip_and_one_click_goes_there` (`1 needs you`) |
| the limits stay under 1000 | `strip::the_strip_gives_way_by_the_width_of_the_window` |
| the panel door does nothing | `strip::the_panel_door_turns_the_panel_of_a_session_and_the_overview_of_home` |
| `Projects` has no focus handle | `strip::the_doors_of_the_strip_are_reached_and_pressed_from_the_keyboard` |
| no dot on a waiting pill | `strip_pills::a_pill_says_its_session_by_a_sign_a_name_and_a_dot_when_it_waits` |
| an empty menu on a pill | `strip_pills::a_right_click_on_a_pill_opens_the_menu_of_its_session` |
| a pill is not carried | `strip_pills::a_pill_carried_onto_the_chat_opens_its_session_beside` |
| left and right walk nothing | `strip_pills::the_pills_are_one_stop_of_the_keyboard_and_left_and_right_walk_them` |
| pills never fold | `strip_pills::pills_that_have_no_room_lose_their_names_and_then_fold_into_more` (1477 wide in 564) |
| the pills in the other order | `strip_pills::every_session_has_a_pill_in_the_order_of_the_list_and_the_pinned_one_first`, `window::the_strip_lists_the_sessions_a_project_folds_its_own_and_a_pin_goes_first` |
| `alt` opens as a click does | `strip_pills::a_click_on_a_pill_opens_its_session_and_alt_opens_it_beside` |
| the plate never glides | `strip_pills::a_plate_lies_under_the_open_pill_and_glides_to_the_next`, `strip_order::the_plate_of_the_open_session_glides_to_the_next` |
| the pointer does not hold the order | `strip_order::nothing_changes_its_place_under_the_pointer` |
| the feather also with the bar | `update::look::a_hidden_bar_leaves_the_feather_beside_the_eagle_and_it_leads_to_the_update` |
| after the review: the scrim does not occlude | `projects_keys::the_foot_of_the_projects_leads_to_the_settings_and_a_click_beside_sends_them_away` (the button beneath is pressed) |
| after the review: every tab beside Home | `commits_open::beside_home_the_island_offers_only_what_needs_no_session` |
| after the review: a carried row leaves the list open | `projects_overlay::a_row_carried_out_of_the_list_closes_it_and_lands_on_the_chat` |
| after the review: Tab is not kept | `projects_overlay::tab_stays_in_the_open_list_and_escape_closes_it_from_anywhere_in_it` |
| after the review: the menu of the rest shows 24 | `strip_names::the_menu_of_the_rest_lists_them_all_with_their_signs_and_says_who_waits` (24 of 33) |
| after the review: the feather does nothing | `update::look::a_hidden_bar_leaves_the_feather_beside_the_eagle_and_it_leads_to_the_update` |
| after the review: the open pill is not named first | `strip_names::the_open_pill_keeps_its_name_and_a_short_name_leaves_its_room_to_a_long_one` |
| after the review: a fallen session has the dot | `strip_names::a_session_whose_checks_fell_has_a_cross_and_not_the_dot_of_a_question` |
| no tooltip on a pill | `row_tooltip::the_tooltip_of_a_pill_says_what_its_session_says_now` |
| `cmd-b` opens nothing | `projects_keys::arrows_walk_the_sessions_and_enter_opens_one` |
| the keyboard is not given back | `projects_keys::cmd_b_calls_the_projects_with_the_keyboard_in_them_and_escape_gives_it_back` |
| no row with the name of the project over a tree | `commits::the_history_of_the_open_project_stands_in_the_right_island` |
| `View` > `Commits` brings nothing | `commits_floor::the_command_puts_the_tree_away_and_brings_it_with_the_keyboard` |
| `Files` brings nothing | `files_tree::the_commands_bring_the_files_beside_from_any_tab` |
| no line of the queue in the overview | `queue::the_tasks_of_the_queue_stand_on_home_in_their_order` |
| the bar counts no missed updates | `window_feed::a_window_that_falls_behind_says_how_much_it_missed` |
| Settings at the foot do nothing | `projects_keys::the_foot_of_the_projects_leads_to_the_settings_and_a_click_beside_sends_them_away` |
| Commits at the foot does nothing | `projects_keys::the_foot_of_the_projects_opens_the_commits_and_the_files_beside` |
| no tip line on Home | `tips::one_hint_at_a_time_and_each_only_once` |
| no toast in a session | `session_toasts::what_a_pill_cannot_say_is_said_over_the_chat_and_home_says_it_itself` |
| a hundred branches at once | `home_overview::past_eight_branches_the_overview_says_how_many_more` |
| an empty tooltip on a waiting island | `home_overview::the_request_of_a_waiting_island_is_told_whole_under_the_pointer` |
| before the repair: the capsule counted the ladder | `home::tests::night::in_the_morning_the_capsule_counts_what_lies_under_it` (`2`, not `1`) |
| before the repair: no capsule of the absence | `home::tests::away::when_only_what_fell_ended_meanwhile_the_absence_still_has_its_capsule` |
| before the repair: the absence under the lanes at 880 | `home::tests::away::a_narrow_window_tells_the_absence_above_its_lanes` |
| the reason of a task on one line | `queue_told::a_long_reason_has_two_lines_under_the_name_and_reads_whole` (18, not 36) |

*Owed*

- **Done on this branch after the review:** five dead `Layout` fields gone; Linux lights room 12px; `tests/all/bar/` split under 400; `Pinned` in the pill tooltip; Commits/Files `panel_tab` kept across restart; queue count and missed updates bring a hidden bar; commit-reader diff clipped to the pane radius; queue reason uses `text_ellipsis`; `+N` menu shares the failed ✕ with the pill; tests for keys/amber of `N need you` from 1184, `aria_selected`/`aria_expanded`, pill keyboard stop, waiting mark for full ink, morning strip count matching the capsule, missed-while-off, queue-while-off, panel-tab memory.

- **Done agent-doable owed tests:** first start keeps the strip alone over the sheet (`first_run::the_first_start_keeps_the_strip_alone_over_the_sheet`); alt-click on a projects row closes the list (`projects_overlay::an_alt_click_on_a_row_closes_the_list_and_opens_beside`); beside pill wears the plate (`strip_pills::a_pill_of_a_session_beside_wears_the_plate_of_glass`); open pill with a variants group (`variants::the_open_pill_of_a_variants_group_stays_chosen`); hover on a pill lights its branch (`commits::a_hover_on_a_pill_highlights_the_branch_of_its_folder`); least window token was 880×684 on this branch; Б-47 holds 678 (`theme::least_window`); `strip::the_strip_at_rest…` asserts the frame count; right-click on the projects scrim closes it; status-bar mutation proofs in `bar/told/tests/hidden.rs` plus forced-bar cells without branch/version. Feature map `sources.md` points at `bar/keys.rs`, `bar/told.rs`, `bar/fit.rs`.

- **First start strip doors:** mock wants eagle, search and settings; backlog asks the owner whether `Projects` belongs there. Skipped until the owner picks the doors.

- **Morning counts:** strip and capsule both say `1` for `a_night` (held by `in_the_morning_the_capsule_counts_what_lies_under_it`); the sentence still says `Two need you` on purpose (failed night step). If a live morning still shows `2 need you` in the strip against `Needs you 1`, that needs the owner with a repro — code paths agree on one session count.

- `far_leaving::who_has_finished_is_only_let_go_when_everything_is_stopped` fell once under load for the reviewer; waits for a real process and file. Run alone here, never red. Not changed.

- The panel in a window of its own shows Commits and Files too, but the window is not glass yet.
- **Words.** No new key. Changed in three tongues: `menu.sidebar` says `Projects` / `Проекты` / `Жобалар`; `commands.sidebar_also` lists what finds it. Gone: `commands.sidebar`, `window.hide_sidebar`, `window.show_sidebar`.

**Islands in motion, lower heads** (`cursor/glass-motion-2dd5`)

*What changed, with its tests*

- Island heads inside a column are `size::ISLAND_HEAD` 46; the strip stays `size::HEAD` 52. `column_head` draws the island height; `strip_head` draws the strip.
- The least window is 880 by 678 (`layout::WINDOW_MIN_HEIGHT`). The strip still costs forty-four over the old edge of eight; six come back from the shorter heads, so the least window sits six under 684.
- `look::one_strip_stands…` holds the shorter heads; `theme::least_window` holds the tokens; `first_chat`, `window_asks`, `editor_merge_layout` and the narrow strip menus use 678.
- A working pill runs its sign on its own `signal::Running` entity, so the strip does not wake on every pulse step. Reduce motion leaves it still. Held by `strip_pills::a_working_pill_runs_its_sign_until_motion_is_reduced`, `strip::the_strip_at_rest_asks_for_no_frames_when_motion_is_reduced`, and `one_tick::`.
- A closing panel leaves as a rimmed island over the middle (`Moving::leaves`), not a solid sheet; the chat glides with it. Held by `slide::the_panel_island_grows_as_it_opens_and_shrinks_as_it_leaves`, `slide::the_chat_glides_to_its_new_place_and_back`, and `slide::with_reduced_motion_the_panel_island_is_simply_there_or_gone`.
- A pill that asks travels sideways to its new place (`strip/moves.rs` + horizontal `Rooms`); Reduce motion puts it there at once. Held by `strip_order::a_session_that_asks_travels_to_its_new_place_when_no_hand_is_near` and `strip_order::with_reduce_motion_a_pill_that_asks_is_at_its_new_place_at_once`.
- A Home card that changes lane travels between the lanes (`home/travel.rs`, session place without section); Reduce motion puts it in the new lane at once. Held by `home::tests::travels::a_card_that_becomes_ready_is_between_its_lanes_mid_travel` and `home::tests::travels::with_reduce_motion_a_card_that_becomes_ready_is_in_the_ready_lane_at_once`.

*State*

- **Done.** Heads of the islands are 46; least window 678 (< 684). Strip unchanged. Working mark is its own entity; `one_tick` stays within a step. Panel leave is an island. Pills travel to a new place. Home cards travel between lanes.
- **Already in the tree from earlier steps:** pill plate glides (`strip/pills.rs` + `motion::Plate`), tab underline glides (`segmented/underline.rs`), panel island opens with `shell/slide.rs` `Edge`.
- **Still owed:** the films, made on a Mac. The plate under a tab came with the second batch of issues.
- Full return to 640 would need heads far below the mock (~46). Six of forty-four is what the mock allows while keeping the same content room the strip raised for.
- Window-share hang: long tests no longer share the machine with short; `ask_frame` asks once per clock step so Comes/travel cannot spin `run_until_parked`; `frame` drains pending animation frames.
- The hover of a pill waits until the pill has come; the travel on Home uses `home::HAIR`.

**Pills that travel** (`cursor/glass-motion-pills-8d70`)

- What changed, with its tests: A pill that changes its place travels 430 ms on the same spring as a row of the list; the others part. Farther than five pill slots it goes out in 60 ms and comes up in its place in 170 ms. With Reduce motion it is simply there. `strip_order::a_session_that_asks_travels_to_its_new_place_when_no_hand_is_near`, `strip_order::with_reduce_motion_a_pill_that_asks_is_at_its_new_place_at_once`.
- The plate under the open pill still glides. While that pill travels the plate hides and the travelling pill wears it.
- **Done.** Strip pills reuse `sidebar::Rooms`; `room()` is the pill width plus `BETWEEN`, so the stacked "top" is the left of the pill. Travellers are drawn absolute, as in the sidebar.
- Working-pill running sign and island leave are unchanged.

**Voice, the first slice** (`cursor/voice-tinyasr-slice1-d60d`)

- Slice 1 of Б-75: the crate `ade-voice` (recording, TinyASR, the download with SHA-256), wired into the message box, words in three languages, `NSMicrophoneUsageDescription` in `Info.plist` and `InfoPlist.strings`.
- TinyASR git `c2e03f26442ab2e4b9e14c3919a85eede2f86d84`; the weights are `TelegramMessenger/TinyASR` on Hugging Face, rev `0b8ad96c026b90e3d47e20fa2b3d7b0c87a68239`. Code and weights are Apache 2.0 since 2026-12-29 (GPL-3.0 before). Packs: `en-ru-uk` 31.9 MiB, `kk-ky` 36.0 MiB; the author names 100 to 120 MiB of memory.
- Tests: without a microphone, without a network, cancelled, a broken pack; recognition on FLEURS in Russian and Kazakh (`#[ignore]`, run with the models in `/tmp/tinyasr-models`).
- **A live microphone and `--smoke` with dictation were not tried: only on the Mac of the owner.**
- Measured on Linux (TinyASR and `en-ru-uk` alone): the release test binary of `ade-voice` 3.0 MiB, `libade_voice.rlib` 479 KiB, `libtinyasr` about 4.4 MiB, peak memory at the recognition of FLEURS ru about 101 MiB (`VmHWM` 103600 KiB). The size of the whole `Usta.dmg` is slice 5, on a Mac; at `v0.12.0-beta.39` it was 57,649,455 bytes.
- What the reviews changed: after a release of the key no microphone starts; an early release still recognizes; a second download cannot write the `.part` of a cancelled one, and cancel says so at once; a finished `.part` answered with 416 is not "offline"; unpacking goes through `.tmp`; what is too long clears the partial words; `Door::forget` on a bad pack; dictation is bound to its session; leaving the window and F4 let go outside the field end the hold; F4 with Fn counts; opening the microphone happens in the background, and a stale opening is dropped; the resampling is continuous; an error of the stream is told with its reason; curl that cannot resolve, connect or wait is `FetchFail::Offline`.
- `cpal::SampleRate` is a `u32`, not a tuple.

*The parts and their names*

- One crate `ade-voice` for every field: the later slices only connect the door.
- The packs lie in `{data}/voice/<pack>/`, not in the image.
- The key is F4, held, or the microphone beside a long text.

**Issues, first batch: crates, one folder, a comment on a line, the morning as text, What is new, a filled in report** (`super/issues-1, part a`)

- **Б-60, the lists of crates.** `docs/CRATES.md` lacked `ade-acp`, `ade-forge`, `ade-lsp`, `ade-services` and `ade-small` and named `ade-host` twice; `CLAUDE.md` lacked `ade-acp`, `ade-lsp` and `ade-services`. Both name all 22 members once now. `crate_lists::every_member_of_the_workspace_stands_once_in_both_lists` compares them with `[workspace] members` and says what is missing, what stands twice and what is no member.
- **Б-61, one folder is one project.** A folder the person picks was already brought to its real path (`ade_project::detect`); the store compared the text and the comparison of paths in the window does not see a slash at the end. `Project::new` and the store write a root one way now (`written_one_way`: no slash at the end, no doubled slash, no `.`), the owner of a folder is looked up by the path and not by its letters, and a move of a project takes along sessions whose folder was kept with a slash. `store_roots::one_folder_written_in_several_ways_is_one_project`, `store_roots::a_folder_kept_with_a_slash_at_its_end_is_known_without_it`, and the window: `projects::adding_a_folder_detects_its_stack_and_a_missing_folder_is_reported`. Two projects of one folder that an old store may already hold are not joined: no way of the window made them. Both can still be saved: a folder is refused only to a new project or to one that moves there, and the row that shares its folder keeps its own spelling, because the index of the store allows one text once. `store_roots::an_old_store_with_both_spellings_of_a_folder_still_saves_both`.
- **Б-62, a path with a space is a mention.** A comment on a line was written as `"docs/release notes.md":3`, which Claude Code does not read as a file. It is `@"docs/release notes.md#L3"` now, the form the editor already gives to the chat (`enclosed::with_lines`). Which form the agent reads was seen on Claude Code 2.1.358 against a local stand-in for the API and stands in `.ade/docs/claude-code-notes.md`: the lines belong inside the quotes, `@"…":3` reads the whole file and loses the line. `panel::changes::comment::tests::a_comment_points_at_its_file_and_line`.
- Known, not changed: `@src/lib.rs:42`, the form of a path without a space, is only read as words: Claude Code attaches nothing for it and opens the file itself. `@src/lib.rs#L42` would attach the line, also for a comment on a removed line, where the line of that number is another one by now.
- **Б-49, the morning summary as a text.** `home/summary.rs` builds it from what Home shows: the first line is the sentence of the night, each line is the result and the notice of `Over`, or the line of the session, so the words are those of the screen and of its language. Sorted as Home sorts: who waits, what failed, not checked, checked. Queue tasks are taken by the time they ended and not by whether they were seen: after a night what ended in it, otherwise what ended in the last 24 hours or in the absence. So the text stays the same after `Mark all as seen`, and a break of ten minutes later in the day does not empty it; the sentence begins with `Lately` then. Sessions without a task are still told only for the last absence. After that the heading leaves Home with its rows; the palette is the way that stays. `home::tests::summary`: two projects with a done, a failed and a waiting task; the same text after the mark; a session without the queue; a short break after the night.
- `ade_core::veil::for_others` is new: words a person gives to others lose keys (`•••`) and the home folder (`~`) and keep the rest. The home of the person goes wherever it stands (`-I/Users/anna/inc`, `vscode://file/Users/anna/a.rs`, a literal `\n` before it) and also in the form with dashes that Claude Code gives its folders (`-Users-anna-work`); only the end of the name is checked. A home of somebody else is a guess by `/Users/` or `/home/` and needs a beginning of a path before it, so `https://harbor.app/home/new` stays. `scrubbed` of the report on a trouble cuts a line at the first path, which would lose the words behind it.
- **New Kazakh phrases for a reader (Б-12):** `home.copy_summary`, `home.summary_copied`, `home.no_summary`, `commands.copy_the_morning`, `commands.copy_the_morning_also`.
- **Б-57, the whole list of What is new.** `told::between` gives everything that came since, the window shows three and `news/rest.rs` unfolds the rest in at most 176 px, so the window still fits into 640 px of height. No version has more than three pieces (a test holds it), so an update by one version looks as before. `news::an_update_over_many_versions_tells_three_and_opens_the_rest` walks it in three languages. The list knows the pieces of `told.rs`, not the changelog; 0.12.0 has no piece there, so an update from 0.11 to 0.12 still opens no window.
- **New Kazakh phrase for a reader (Б-12):** `news.more`.
- **Б-52, a filled in form.** `about/form.rs` makes the address: the title is the first line of the person's words (72 letters, cut between words), the body is what the window shows. Who is not signed in is led through `github.com/login?return_to=…`, where the address is encoded once more, so that longer address is held under 7,500 bytes: GitHub refuses one a little above 8,000. A Cyrillic letter takes ten bytes there, so about seven hundred letters fit, less what the details take. What does not fit goes the old way: copied, the empty form opens, and the button and the line under it say so before the press. When it fits the clipboard is not touched.
- The text of the address reaches GitHub when the page opens, before the person posts. So the words of the person, which went as written until now, go through `veil::for_others`; the window says so. `report::the_form_holds_no_key_and_no_home`.
- **New or changed Kazakh phrases for a reader (Б-12):** `about.own_words_go_without_keys`, `about.looks_like_a_key`, `about.open_github`, `about.sends_nothing`, `about.too_long_to_fill_in`, `about.filled_in`; one line of `README.kk.md`.
- Not walked: the page of GitHub itself, signed in and signed out.

**Issues, first batch: an issue and a list for the night, the forecast** (`super/issues-1, part b`)

- Б-51 (issue #99). The issue travels inside the task (`ade_core::TaskIssue`: link, author, text, branch), because a task may begin days later, without a window and without the server. The host writes the text as a file beside the session when the task begins (`ade-host/src/queue/issue.rs`), links the issue to the session, which is what makes a pull request say "Closes #12", and marks the session as holding the words of somebody else when the author is not the person: then Claude asks before each command, as in New session, and the form says so before the night.
- The issues of tasks stand in a table of their own, `queue_issues`, made by the first write and outside the numbered steps of the schema, for the reason of `session_signs`: 0.11.0 and later still open the file. A host of an earlier version, which goes on as long as its agents work, does not know the field and would run such a task with "Work on issue 12" alone; a list it would not understand at all, and the form would wait for ever. So the link asks a host of another build for neither (`QueueDo::is_lost_on_an_earlier_host`): the form says at once "Your agents run in an earlier Usta", and nothing is kept to be sent later. Told apart by the version, so two builds with the same number count as one.
- Enter before the issue was read waits for it and adds the task then. When the answer is a refusal nothing is added, and a second Enter adds the words as plain text.
- Б-50 (issue #98). A list is told by how it came, not by how it looks: at least two lines in one piece into an empty field, or over all of its words, so lines typed one by one and a log under a question stay one task. Words from a saved request and a text of several lines that was typed stay one task too, also when the form was left for the checks or for Claude and comes back; a list comes back as a list with its ticks. A line that was ticked in the note (`[x]`, `☑`) comes without a tick. More than 30 lines or a code fence is no list.
- The list goes to the host as one request, `QueueDo::Several`, and into the store in one transaction: all of it or nothing. With "after the task above" the first waits for the task above and each next one for the one before it in the list.
- A row with an issue says what the block of a single task says: whose words they are, that the issue is closed, that hidden text was removed, that Claude will ask.
- The issues of a list are read one after another, not all at once, so that thirty links do not start thirty `gh`.
- Б-56 (issue #104). The numbers are `ade_core::forecast`, unchanged; `forecast::OfTheQueue` adds only two things: the prices of each task come from its own project, and a task is named as one that will probably not come when the middle of the range up to and including it lies past the reserve. The upper end alone says "may reach". What a task that has begun already spent is taken off its price.
- The history (prices, steps, what was used last) is read from the store in the background when the projects of the queue or the number of finished tasks change, so the forecast stands before the first task of the night has told anything. Is every task set to an hour, what is used is counted for that hour: a five-hour window that was reset by then is empty. A mixed queue, free tasks now and others at two at night, is counted as if all began now, so it says rather too much than too little.

**Issues, first batch: a message into the turn, find, copy, saved requests** (`super/issues-1, part c`)

- Б-89: Enter keeps a message in the queue of Usta until the turn is over; force types it into Claude Code and presses `Ctrl+X Ctrl+S`, its documented `chat:sendNow`, instead of Enter (2.1.275 and later). Claude Code decides what happens to the work: commands and subagents go on in the background, an answer half written is cut off. An older or unknown version and a guest agent get the way that was already proven: Escape, then the message first in the queue; while Claude Code asks something no Escape is pressed and the message waits in the queue. Commands (`/`, `!`, `#`) are never forced, because Claude Code holds them until the end of the turn whatever is pressed. Tests: `composer_force`, `composer_queue`, `composer_keys`, `composer_stop`. From the paste to the key nothing of the queue goes into the same field, and a turn that ended in between gets a plain Enter. Not seen live with a signed-in Claude Code yet. Known: a forced message that Claude Code takes into a running turn and then loses is not told to the person; `UserPromptSubmit` for such a message was never seen live, and a warning without that knowledge would be wrong more often than right.
- Б-53: the search reads the conversation from the history in the background and builds the same rows the chat shows, so earlier pages and packed conversations are found without being on the screen; going to a place brings its page. Words are counted as they are read: marks of Markdown do not count, of a folded line what it shows when it is open. Not searched: drawings, cards of the device board, rules. What the agent says meanwhile is counted after two seconds and the place stays. `cmd-shift-g` belongs to the search only while it is open.
- Б-54: copying and saving read the same whole conversation. A place in the project is written from its root (`format::from_the_root`), then the whole goes through `veil::for_others`: keys are hidden and a home folder becomes `~`. Other paths and routes such as `/api/v1/users` stay as they were said. The output of commands is not written, only one line for each act.
- Б-55: saved requests live in `saved-prompts.json` beside the settings, not in the database, so no schema changes and an older host stays usable. A file that cannot be read is put aside, never overwritten. At most 200, each up to 20 000 letters. A text that `veil` finds a key in is refused. With no project in view a press opens the form of a new session with the text in it.

**Issues, first batch: phones over a cable** (`super/issues-1, part d`)

- **Б-78.** `ade-devices/src/phones` reads `adb devices -l` and `devicectl list devices --json-output`. A phone is `android:<serial>` or `ios:<udid>`. The look goes in the background, every three seconds, only while Preview is shown. No Android tools or an Xcode before 15 is said in the list and is no error.
- **Б-79.** `Link::to` still refuses every serial that is not an emulator; a phone goes only through `Link::to_a_phone`, which the toolbox reaches only for a phone the person chose. The choice belongs to the session in which it was made or run: other sessions and projects stay outside, and a phone that did not come is not left open. The hand of the person has no fence. The hand of an agent has one: the package has to be `DEBUGGABLE`, an address is not opened, and a touch, the tree or a screenshot needs that app in front, both its activity (`mFocusedApp`) and its window (`mCurrentFocus`): under the open shade or a lock screen it is refused, a popup of the app is allowed. Android phones and iPhones are looked for at the same time, and starting an emulator waits for neither `devicectl` nor a list.
- **Б-80.** The line of Run is made from the approved command and the chosen device, so an approval still holds for the command of the project. A device is started only for a line that goes to it: a web server runs without the phone. A reload on save watches every session of its own. `flutter daemon` was not taken: the keys of `flutter run` in its own terminal do the same with less.
- **Б-81.** The log of Android is `logcat` of the process of the app and starts again when the app does or when `logcat` itself ends, from the last line it had. The log of an iPhone and of `flutter run` is what the run prints. The lines stay on the Mac; the person sends them.
- **Not proven on a phone.** Everything here ran against pretended `adb`, `devicectl`, `xcodebuild` and `flutter`, with outputs written from documentation and memory. Б-87 is the check on real phones. First to look at: the fields of `devicectl` (`tunnelState`, `ddiServicesAvailable`, `developerModeStatus`), the `flags=[ … DEBUGGABLE … ]` of `dumpsys package`, `mFocusedApp` and `mCurrentFocus` of `dumpsys window`, the place of the built `.app`, the words of Xcode about signing, and the listing of `systemCrashLogs`.
- **Known.** `ade-bridge/src/phone_guard.rs` reads a command in the shell of an agent (`shell_parts.rs` takes it apart: quotes, substitutions, texts for `cat <<EOF`). Only a program that is run counts, a mention in `rg` or a commit does not. On a named phone, with `-d` or with a serial only the shell knows, an agent may call `devices`, `get-state`, `logcat`, `shell getprop` and `shell pidof`, nothing else; `ANDROID_SERIAL` counts from its `export` on. Without any serial only what installs, removes or erases is asked to name the emulator, a touch is not. It does not see through a script file, a bare `flutter run` or `gradlew installDebug`; that waits for Б-85.
- **Known.** Typing on an Android phone takes only plain Latin text. Settings of a device in a scenario are refused on a phone. An iPhone has no picture and no touches (Б-82, Б-83).

**Issues, second batch: calls and prices of MCP servers** (`super/issues-2, part b`)

- **Б-93, the card of an MCP call** (issue #159). `ade_core::ServerCall` reads a call out of a trace event: server, tool, input, answer, state. Only a tool with one name counts, so a title of another agent (`gemini: Delete notes.md`) is no MCP call. `Timeline::waits_for_you` finds the open question of the same agent about the same tool with the same words, so of two equal calls side by side only the asked one waits.
- The calls of Usta's own server unfold too now: before, what a device tool answered stood nowhere, a test held that. The row itself keeps its human words (`Tapped Wait`); `usta: device_tap` stands in the sign and in the first line of what unfolds.
- The proof is a recording: Claude Code 2.1.358 with a local stand-in for the API, a foreign server `github` (a good and a refused call), a server named `usta` and a subagent: `crates/ade-bridge/tests/fixtures/server_calls.jsonl`, `replay::recorded_calls_of_servers_are_told_with_their_state_time_and_caller`. The window: `server_calls::*` of `ade-ui`.
- The time is the one between the two hooks, so it holds the wait for the permission as well. An answer is kept up to 24 KB, as before; "whole" is what was kept. An answer that is only a picture is told as `[image]` and no longer as raw JSON with its bytes.
- **Б-94, the price of MCP servers** (issue #160). No list of tools lies on this disk: Claude Code keeps none, a transcript names only the tools that were called. So the numbers come from Claude Code itself, by `claude -p "/context"`, and only after the person presses the button, as in Connections: it starts the servers of the project. No model is asked, only the counting of tokens; whether a plan counts that was not seen here, there is no signed-in account in the cloud.
- `claude -p` starts servers of `.mcp.json` nobody approved, in a folder nobody trusted as well. Usta reads the approvals again right before it asks, switches every other server off for this one run, runs no hooks and leaves no conversation behind. A folder that is not trusted, or settings that cannot be read, are not counted at all. What was seen stands in `.ade/docs/claude-code-notes.md`.
- The sum is the sum of the rows, not rounded; every number wears `≈`. A server that is off has no number. Usta's own server is weighed by Usta (`catalog::as_sent`, `knowledge::tokens`). It is not in the two sentences about requests, because Usta adds it only when a session starts. Connectors of claude.ai that Claude Code names and no file does stand in the list too.
- A count lives as long as the window, as a check of Connections does. A Claude Code that does not know `/context` with `-p` gives "Claude Code did not count the tokens"; an old one could take the words for a message to the model, which was not tried.
- `knowledge::prices::*` in `ade-project`, `weights::*` in `ade-services`, `server_prices::*` in `ade-ui`.
- **Б-91, the word infographic** (issue #90), only the wording. The instructions of Usta's server and the descriptions of `draw_picture` and `draw_chart` name «infographic / инфографика», say that no artifact and no code file takes its place, and that a large one is a page in Preview. The instructions stay within the 2,048 characters Claude Code reads; for that a few sentences about devices became shorter. **The live proof is missing:** nobody has yet asked a real, signed-in Claude Code in a session of Usta for an infographic, so the issue stays open.
- **New Kazakh phrases for a reader (Б-12):** all of `called.toml`, `labels.server_errors`, and in `knowledge.toml` from `no_data` to `could_not_count`.
- **After the review of Б-93.** In an object whose `name`, `key`, `element`, `label`, `field`, `variable`, `selector`, `target`, `placeholder`, `id` or `type` speaks of a secret, `value`, `values`, `text` and `default` are hidden (`veil::speaks_of_a_secret` reads the words of a phrase and of camelCase; `call_told::tests::a_value_whose_neighbour_names_a_secret_is_not_shown`). Rather one value too many than one too few: `{"label": "Key features", "text": …}` is hidden as well. An unfolded call is read and searched for keys once for its event, its length and the language, not at every repaint (`session::told_calls`, at most 64 are kept, `a_call_is_read_once_until_it_or_its_length_changes`).

**Issues, second batch: Settings as islands, voice in every field, the plate, the demo** (`super/issues-2, part c`)

- Б-47: the mark of the open tab was a line, now it is a plate (`segmented/ground.rs`, painted before the words so they stay on it; the engine of the line, its glide and its state are kept). `motion::a_plate_lies_under_the_open_tab_and_glides_to_the_next` also holds that nothing asks for frames at rest, `motion::with_reduced_motion_the_plate_is_under_the_next_tab_at_once` the other half, `the_plate_glides_to_another_word_and_follows_its_own_at_once` the arithmetic. In the panel the mark had never glided to or from Preview and Terminal: these two are drawn outside `Kept`, so their tabs were another element with a state of its own; they go through it now too, uncached as before. Owed: the films, made on a Mac.
- Б-59: the story has three more acts: `Oversees`, `Sleeps`, `Wakes`. The night (`demo/scene/minute_night.rs`) begins at the last eleven in the evening that is eight hours gone, so Home calls it a night at any hour. The three places are over about 26 seconds after Start and the question comes at 31; Start presses itself after eight. A question still waits for a person, by the decision of the earlier story: nobody answers for them. `minute::the_overview_the_phone_and_the_night_are_seen_in_a_minute_nobody_touches`, `minute::the_minute_tells_its_acts_in_their_order`.
- Б-75, after the review: `Voice` keeps the field of a key pressed during recognition as `next` and never changes where the words on their way go. A `Spot` may say whether its field still belongs to what it was said for (`staying`); a message and a comment put the words into the kept draft of their session, the forms of agents and skills, the side talk and the filter of Files drop them. Fields made anew for every form (dialogs, cards, pull requests, knowledge) need nothing: their field goes with them. Tests: `voice_places`.

- Б-90: every setting that was there is there, in the order it had. `Chapter` names the twelve chapters once (`settings/chapters.rs`); each answers with an `Isle` of `Line`s, and a `Line` knows the words it says, so the search reads the same names and explanations the person reads, in the language of the window, and no second list can drift from the page. The chapter "Model" of the small local jobs is called "Local model": alone in a list "Model" said nothing. The page keeps one scroll, so everything that led to Usage or to Usta leads there as before. The room of the page is never under 864, so there is no narrow form: at 880 the rows beside the list are 644 wide. Tests: `settings_islands`, `settings_usage`.
- Б-75, slices 2 to 4: recording, download and recognition moved out of the chat into one door for the app, `ade-ui/src/voice`. A field names a `Spot`, its place and where the words go; `folio::blank` and `folio::lines` do it for every form, so a new form hears by itself. Not connected on purpose: masked fields (`Blank::secret`), fields of code (`Blank::code`: commands of checks, of the server, of an own agent, the paths of a rule), the line of code edited in Changes, the new name of a symbol, and the gallery. In a search the full stop that the recognizer adds is cut. A reason (no microphone, no permission) goes after eight seconds; in the chat it stayed until the next press. The mark of a stopped download said "Cancel download" and now says "Download stopped". Tests: `voice` with pretended ears (`support/ears.rs`: recorded samples in, words out); the recognizer itself is held by `ade-voice` on FLEURS.
- Б-75 still needs a Mac: slice 5 (the size of `Usta.dmg`, the memory at recognition inside the app, the pack leaving with the data folder) and a live microphone in Russian and Kazakh.

**Issues, second batch: an agent and a phone of a person** (`super/issues-2, part d`)

- **Б-85.** New tools of `ade-mcp` (`src/cable.rs`, `toolbox/cable`): `device_logs`, `device_install`, `device_run`, `device_app`. They reach only a phone the person chose in this session, and only the app whose id Usta reads from the project; on Android it has to be a debug build. The card is held twice. The guard of the bridge asks before the call in every mode, also with `Ask before what cannot be undone` off (`ade-core/src/guard/on_a_phone.rs`). And the toolbox does only what was shown on that card and allowed there, once, within half an hour: a call nobody was asked about, another build or another line is refused, so an agent without hooks changes nothing either.
- **Б-85, Б-86, after a review.** A yes is a yes only when it was given. The toolbox keeps a sheet for each card (`toolbox/cable/agreed.rs`): read, shown, allowed or left, with the words that stood on it. The bridge tells it through `Tools::stands` (over the host as `ToolAsked::Stands`), and only an allowed sheet lets a call through, once, within half an hour. A no throws it away. The dialog in the terminal tells Usta nothing but that the question is gone, the same after a yes and after a no. So there the sheet lets only the very call it was about, by its `tool_use` id: Claude Code sends that call only after a yes, and a repeat has another id. It is good for a minute after the question left Usta. Without an id it is refused, and the agent is told to have it answered on the card.
- **No plan, no question.** What cannot be read in three seconds is refused with "try again" and never asked; a reason such as a missing build goes straight to the agent. A plan that comes late lies there without a yes and goes after a minute.
- **iPhone.** Link, file and removal first ask `devicectl device info apps --bundle-id … --json-output` for `builtByDeveloper`.
- **The build.** `ade_devices::app_in` reads the package out of `AndroidManifest.xml` in an `.apk` and the id out of `Info.plist` in an `.app`, without `aapt` and `plutil`. Another id is a warning and no refusal, because a flavor or `applicationIdSuffix` gives a debug build an id of its own. The same build means every file of an `.app`: their number, their size and the latest change.
- **`device_run`** does not begin when the agent was already told that Usta did not answer; one that began in time is waited for up to 20 s more.
- **Known.** A host that was started by an earlier Usta tells nothing about cards, so until it is replaced every change on a phone is refused.
- **Б-85, the shell.** `phone_guard` knows bare `flutter run`, `install`, `drive` and integration tests, the tasks of Gradle that install, uninstall or test on a device, `react-native`, `expo`, `cap` and `cordova`, `xcodebuild test` for a device, and the tools that only know iPhones. A command that names no device is stopped only while a phone is plugged in: `adb devices` says it for Android, `ioreg -p IOUSB` for an iPhone, at most four seconds each and only for such a command. Uninstalling, clearing, `fastboot` and other erasing from the shell stay refused; there is a tool with a card for what may be done.
- **Б-85, Run.** `device_run` presses Run in the window (`cockpit/wired/workshop.rs`): the approved command, the chosen phone, the Run tab. The log of an iPhone is what that run printed.
- **Б-86.** `device_link` (`am start -p <app>`, `devicectl … --payload-url`), `device_get` and `device_put` (`run-as`, `devicectl … appDataContainer`), `device_app` with `allow` and `forbid` (`pm grant`, `pm revoke`), `device_record` (`screenrecord`, at most a minute). A link and reading a file of the own app need no card. Phones over Wi-Fi go the same way, by the serial adb gives them.
- **Б-88.** The three README pages and the feature map.
- **Not proven on a phone.** All of it ran against pretended `adb`, `devicectl`, `ioreg` and `flutter`. To look at first in Б-87: that Claude Code shows the card for `mcp__usta__device_app` in Auto and with `--allowedTools`, `ioreg -p IOUSB` naming an iPhone, `devicectl device copy` with a path inside the container, `--payload-url`, `builtByDeveloper` of an app put there by Xcode, a yes and a no in the terminal instead of on the card, `screenrecord` into `/data/local/tmp`.
- **Known.** An iPhone that is only in the same Wi-Fi is not seen by the guard of a bare `flutter run`. A script file with the same command inside gets around the guard, as everywhere. A flavor with an id of its own is not known as the app of the project. Erasing data, permissions and a film do not exist for an iPhone. The other agents that do not ask through Claude Code hooks can look and open, and are refused everything that needs a card.

**Issues, third batch: the settings file letter for letter** (`super/issues-3, part b`)

- **Б-38, the debt of an agent** (issue #122), points 6, 7, 10, 13, 16 and 17.
- **Point 6.** `install/layout.rs` reads where each part of the JSON text stands and cuts out or puts in only the parts of Usta. The result is read again and compared with what the older way, over values, would give; when the two differ in anything, the older way writes the file anew and the step stays `Changes`. So the new way can keep more, never lose more. A step that only cuts is `Does::Trims`; the question names such a file only in its first sentence. The bytes that stood there before Usta still come back from the record when nothing else changed. A read-only file is still written through and keeps its rights: refusing it would silence a typed `claude` there, that decision of the first night was left. `own_layout::*`, eight layouts there and back without any record.
- **Points 16 and 17.** Git's note of a copy whose folder is gone is looked for in the folders beside its old place and beside the project: a folder counts only when its `.git` file names that very note. The home folder and what stands above it are not searched, a look into Documents or Desktop would make macOS ask; a copy moved elsewhere is therefore not found, and nothing is said of it, because a note without a folder is most often a copy that was deleted. A git folder that is not `.git` of the project counts when it proves itself: a bare one that is the project or lies right in it, or one whose `core.worktree` and the `.git` file of the project name each other. `git init --separate-git-dir` leaves no such proof: `Steps::may_have_copies_nobody_finds`, told in the question, nothing is guessed. `far_copies::*`.
- **Point 7.** `.git/usta` holds the points to go back to and what was thrown away, so it is work of the person and is not deleted. The question names it now (`Steps::keeps_earlier_states`). Whether a button should delete it is a question for the owner.
- **Point 13.** Sessions of Usta bring its hooks along on their command line, so a leave does not make them deaf: that is what the question says. A run with a real, signed-in Claude Code was not made, there is none in the cloud.
- **Point 10.** `ade_project::look` names a mistake behind a link before the link; the ground is looked at again every 15 s while a link stands there. A task of the queue in such a folder with a mistake behind the link does not begin any more, as with a mistake in a plain file.
- **Left of Б-38:** point 8 (a line in `.git/info/exclude` from Usta 0.11.0 or earlier: it reads like one a person wrote, only asking would tell), point 9 (the thirty days are counted by the clock of the wall), the read-only file of point 6, the run with a real Claude Code of point 13.
- **New Kazakh phrases for a reader (Б-12):** `settings.copies_unknown`, `settings.points_stay`, `settings.sessions_go_on`, `projects.copies_unknown`, `projects.points_stay`.

*The parts and their names*

- **An edit of a person's JSON is an edit of its text** (`install/layout.rs`): cut or put in by place, read again, compared by value, and written anew only when the two do not agree.
- **The git folder of a project** is found in one place (`install/trees.rs`): `.git`, the shared folder of a worktree, or a folder apart that proves by both links or by its place that it belongs to the project.

**Work with the lid closed: built, off, not proven** (`super/lid-closed`)

*Step 1: what macOS allows for "work with the lid closed" (2026-12-28)*

Read before any code. Sources are named with each claim. "Read here" means read on the dev Mac (macOS 26.6.2, build 25G83, Mac16,7, Apple M4 Pro) with commands that change nothing: `man`, `pmset -g`, `ioreg`, `strings`, `notifyutil -g`. Nothing was set on that Mac, so every claim about what a real lid does is **not verified** and stands in issue #96 (Б-48, `backlog:owner`) as a recipe.

Apple's sources are the open ones on GitHub, `main` on that day: `apple-oss-distributions/xnu` (xnu-12377.1.9, macOS 26.0), `PowerManagement` (1846.0.25.0.1), `IOKitUser` (100231.100.18.0.1), `Libc`. The dev Mac runs xnu-12377.161.14, so 26.6 may differ.

**1. What keeps an Apple Silicon MacBook awake with the lid closed, without an external display**

- No power assertion open to a third party does. `IOPMLib.h` on `PreventUserIdleSystemSleep` (the one the host holds today): "The system may still sleep for lid close, Apple menu, low battery, or other sleep reasons." Apple's release note on IOKit power management: "Neither this API nor any other API allow an application to prevent forced system sleep (e.g. lid close sleep…)" (`developer.apple.com/library/archive/releasenotes/Darwin/RN-IOKitPowerManagment`). `PreventSystemSleep` (`caffeinate -s`) is "valid only when system is running on AC power" (`man caffeinate`, read here), is deprecated in the header, and keeps Dark Wake, not a working Mac. The assertion property that does apply on lid close needs the entitlement `com.apple.private.iokit.assertonlidclose` (`pmconfigd/PMAssertions.c`), which only Apple has.
- The kernel decides in one line, `IOPMrootDomain::shouldSleepOnClamshellClosed` (`xnu/iokit/Kernel/IOPMrootDomain.cpp`): `return !clamshellDisabled && !(desktopMode && acAdaptorConnected) && !clamshellSleepDisableMask;`. Two things a program can reach change it:
  - **`pmset disablesleep 1`** sets `SleepDisabled`, which the kernel reads as `userDisabledAllSleep`, "user-space sleep kill switch" (`checkSystemSleepAllowed`, same file). It refuses **every** sleep: idle, lid, Apple menu, and also the sleep on low battery and in a thermal emergency, because the kill switch is checked before them. It is global: `pmset.m` calls it "system-wide settings, not tied to power source", and `-a`, `-b`, `-c` are not read for this key. It is **kept across a restart**: `IOPMSetSystemPowerSetting` writes it to the preferences of `com.apple.PowerManagement` and `powerd` applies it again at start (`pmconfigd/PMSettings.m`, `PMSettings_prime`). It needs root (`IOPMEnergyPrefs.c`: `if ((getuid() != 0) && (geteuid() != 0)) return kIOReturnNotPrivileged;`). Read here: `man pmset` does not name `disablesleep` at all, the binary has the word, and `ioreg -r -c IOPMrootDomain -d 1` shows `"SleepDisabled" = No`.
  - **Selector 12 of the user client of `IOPMrootDomain`**, `kPMSetClamshellSleepState` (`xnu/iokit/IOKit/pwr_mgt/IOPMLibDefs.h`), sets one bit of `clamshellSleepDisableMask` (`RootDomainUserClient.cpp` → `setClamShellSleepDisable(…, kClamshellSleepDisablePowerd)`). It switches off **only** the sleep of the lid: idle sleep, the Apple menu, low battery and a thermal emergency keep working. In the open source it asks for no root and no entitlement (`.checkEntitlement = NULL` in the dispatch table). It is **not kept across a restart** (the mask starts at 0) and it is not cleared when the caller exits. When the bit is cleared while the lid is closed the kernel looks again at once and sleeps (`setClamShellSleepDisable`). The bit is the one `powerd` itself uses: `powerd` writes it only when its own answer changes (`setClamshellSleepState` in `PMAssertions.c`), which happens after each sleep and wake and when an external display comes or goes, so a value of ours can be overwritten then and has to be looked at again. This is no documented API. The SDK does name the number (`IOKit.framework/Headers/pwr_mgt/IOPMLibDefs.h:43`, `#define kPMSetClamshellSleepState 12`, the same from 10.9 to 26.5), and nothing describes it. It is what Amphetamine, a sandboxed App Store app, does for its "closed-display mode": its author's public fail-safe (`github.com/x74353/Amphetamine-Enhancer`, `CDMManager/AppDelegate.m`) is exactly `IOServiceOpen(IOPMrootDomain)` and `IOConnectCallScalarMethod(connection, kPMSetClamshellSleepState, …)`. The same author's release notes say the mode "would fail if you connected/disconnected your Mac from an external power source" on Apple Silicon, and his newer root daemon uses `pmset -a disablesleep 1` instead.
- The display, the network, the fans in that state: Apple says nothing we found. `powerd` passes the lid to WindowServer (`PMDisplay.m`, `requestClamshellState`); what WindowServer does with the panel is not in the open source. Not verified.
- Heat: Apple supports a closed lid only with an external display, power, keyboard and mouse (`support.apple.com/102501`). On temperature (`support.apple.com/102336`): use it "where the ambient temperature is between 50° and 95° F (10° and 35° C)", "Don't use your Mac laptop in your bed, on a pillow, or under bedding", "Don't put anything over the keyboard." Nothing from Apple says a closed lid alone is harmful, and nothing says it is fine.
- What a program can read without any right (all read here): the lid, `"AppleClamshellState"` of `IOPMrootDomain` (its neighbour `"AppleClamshellCausesSleep"` is no answer to anything, see "What a review found"); the power, `IOPSGetProvidingPowerSourceType` (the host does this today); the heat, the notify key `com.apple.system.thermalpressurelevel` (`libkern/OSThermalNotification.h`: nominal 0, moderate 1, heavy 2, trapping 3, sleeping 4; `ProcessInfo.thermalState` serious and critical are 2 and above). `pmset -g therm` says nothing useful on this Mac.

**2. What needs root, and the honest ways to get it**

Only `disablesleep` needs root. The ways, with what a person sees and what stays (Apple: TN2065, `developer.apple.com/documentation/servicemanagement`, `man launchd.plist`, `man sudoers`; none of it was run here):

| Way | What the person sees | Signing | What stays on the Mac |
| - | - | - | - |
| `osascript … with administrator privileges` | a password dialog that names "osascript", once for each run (the five minutes of grace are for one script runner) | none, an ad-hoc build can do it | no program; **the setting itself stays**, see 3 |
| `AuthorizationExecuteWithPrivileges` | the same dialog | none; deprecated since 10.7, still exported | the same |
| `SMAppService.daemon` | "background item added", and an administrator must allow it in Login Items; the person can switch it off there | a Developer ID build; an ad-hoc build is refused | a root daemon in the bundle, bootstrapped at every start |
| a plist written into `/Library/LaunchDaemons` | the same notice, under the name of `sh` or "unidentified developer", and the same switch | none | a root job until root removes it |
| a line in `/etc/sudoers.d` | one password to install, then never again | none | every process of that person may run the command without a password, for ever |

**3. How it is turned back, and what a crash leaves**

- `disablesleep` stays on until root runs `pmset` again. A root watcher started by the password dialog can put it back when the host is gone, when power is lost or after a time. It cannot after a restart: a restart sends `SIGTERM` and then `SIGKILL` "by an intentionally indeterminate period of time" (`man 8 shutdown`), a panic or a held power button sends nothing, and the setting is read again from disk at the next start. Then the kill switch is on with nobody to turn it back, and the Mac no longer sleeps for a closed lid, low battery or a thermal emergency. Only a root job that runs at start closes this, which is one of the two daemon rows above: its own notice in Login Items, a switch there that disarms it, and for `SMAppService` its own signing and approval. None of that can be tried on the dev Mac.
- The lid bit of selector 12 needs nobody: a restart clears it, `powerd` clears it after the next sleep and wake, and any process of the person may clear it without a password, so the host can repair it at its next start.

**What this decides.** The shape first thought of (a password, `pmset disablesleep`, a root watcher) is wrong for this Mac on three counts found above: the setting switches off the two sleeps that protect a Mac in a bag, it outlives a restart, and making that safe needs a root job at start. The switch is built on selector 12 instead: no password, no root, nothing installed, the same on an ad-hoc and a signed build, and every way of ending leaves macOS with its own rule or one sleep away from it. Its price is said in the words of the switch: it is not an interface Apple documents, macOS may refuse it after an update, and then the switch says so and the Mac sleeps as before.

*What a review found, and what it changed (same day)*

The first build read `AppleClamshellCausesSleep` to learn what stood before, whether macOS took the request, and whether somebody else held the lid. A review showed from the kernel's source that this property does not follow selector 12: `setClamShellSleepDisable` changes the mask and publishes nothing, the property is written only in `sendClientClamshellNotification`, at an event of the lid, the charger or desktop mode (xnu 8792 to 12377.121.6). On the dev Mac it read `No` on battery, lid open, no display, after `powerd` had cleared the bit. With that reading the first build would have said "refused" and let go at once, or said "held" without asking, or cleared a bit `powerd` had set for an external display. **Nothing a program can read follows the bit**: not this property, not `copyProperty`, not `pmset -g`. So the second build knows only what it did itself.

*Step 2: what is built now, and why this shape*

- **One switch, the person's own.** `Prefs.lid_closed` (off, and off when the file is unclear), turned only by the click in `ade-ui/src/settings/lid.rs`. The window puts it into the `Outfit` it gives the host. **The host obeys a window, not a file**: what `queue.json` kept from the host before is not believed for the lid until a window has spoken in this life of the host (`a_host_that_leaves_gives_the_lid_back_and_a_new_one_obeys_a_window_not_its_file`). No table of the store changed.
- **On only while it is needed.** `ade-host/src/awake.rs` asks for the lid at the same moment it holds its assertion: an agent works, a task waits for its hour on power, the phone waits for an answer, and the minute after.
- **What Usta knows is what Usta asked.** "Taken" is the kernel's own answer to the request and nothing else. Because `powerd` may clear the bit behind Usta (after every sleep and wake, when a display goes), Usta asks again at every look, four times a minute while the lid matters. A macOS that says yes and does nothing cannot be seen by Usta at all; only a real lid shows it.
- **Guards, in one list.** `ade_core::LID_GUARDS`: `Display`, `Power`, `Heat`. The host walks the list and the words of the switch are built from it. Each guard answers yes, no or "could not be read", and **what could not be read holds the lid back** (`Unread`), with its own line in the journal and its own sentence on Home.
- **Beside another display Usta does not touch the bit at all**, neither to set nor to clear, and the same when the displays cannot be read. On Apple Silicon the closed-lid mode with an external display reaches the kernel through the same bit (`PMDisplay.m` `isDesktopMode`, `PMAssertions.c` `kClamshellDisableDesktopMode`), `powerd` writes it only when its own answer changes, so a bit cleared by Usta would not come back until the display is plugged again. A lid Usta held when the display came stays marked as Usta's and is given back when the display is gone. The pretended Mac of the tests fails any test that touches the lid beside a display.
- **A lid is given back only when macOS took it back.** A failed give-back keeps the mark and the ownership, says `NotGivenBack` and is tried again at every look, by the watcher and by the next host. `NotGivenBack` and `Refused` are told as a notice of the window (`ade-ui/src/cockpit/lid.rs`, the toast every trouble of the cockpit uses), once for each time the state comes: it is seen without pointing and when nobody works. That place was chosen because Home is being rebuilt in another branch and the notice touches no file of it.
- **It goes back without the host.** Every hold leaves a mark, `host/lid-held`, written before the request and touched at every look. The host's parent process gives the lid back when the worker ends in any way, also when it never stood and when the parent is told to stop, and when the mark was not touched for five minutes; it looks once a minute. **It does not leave while a mark is left**: when the give-back was not possible (another display, or macOS did not take it), it lets another host be raised and goes on looking once a minute until the mark is gone (`awake/watcher.rs`, `parent.rs` `stays_until`). The next host takes a marked lid over and gives it back at its first look if nobody needs it. While nobody wants the lid and none is held, the Mac is not even read.
- **The queue's rule.** "With the lid closed nothing new begins" was never code: the Mac slept. It stays so whenever the lid is not held. The decision table is `awake::lid::tests::the_lid_is_held_only_when_it_is_wanted_alone_at_the_wall_and_cool`.
- **Who can turn it.** No tool of Usta gives it to an agent (`ade-mcp` `power::`), the pref is assigned in one file (`ade-host` `lid::only_the_click_in_settings…`), and an agent's own `pmset` is asked about as a change of the Mac. An agent with a shell on this Mac can still write `settings.json` of Usta, which the window believes at its next start as it believes every setting there, and can call macOS itself without Usta: the request needs no right. The switch therefore gives an agent nothing it did not have, and Usta does not claim to stop it.
- **No test and no driver run touches a real lid.** The kernel is reached only through `MacLid`, and only `usta-host`'s `main.rs` makes one. `ade_host::run` and `Mac::itself()` carry `NoLid`.

*What is proven from the sources, and what only a real lid shows*

Proven by reading Apple's sources (xnu 10.9 to 26.5, `powerd` main): the number of the selector; that this shape of call can neither sleep, shut down nor restart a Mac; that no right is asked; that the bit is not kept across a restart; that it switches off only the sleep of the lid; that `powerd` rewrites it after a sleep and a wake; that nothing readable follows it.

Only a real MacBook shows: whether macOS 26.6 (its kernel source is not published) takes the request and then stays awake with the lid closed; whether asking again four times a minute is often enough against `powerd`; what the panel, the network and the fans do; how warm it gets; whether `CGGetOnlineDisplayList` in the host, a process without a window, sees an external display.

*The owner's recipe, walked on paper against the code*

Nobody may play it but the owner, so each step was checked against what the code does:

- **The trial copy.** `ade-ui --data /tmp/usta-lid/usta.db <folder>` keeps its settings in `/tmp/usta-lid/settings.json` (`Launch::prefs_file`), starts `usta-host` from beside itself (`terminals/host.rs` `program`) as `usta-host run --data /tmp/usta-lid --store … --journal /tmp/usta-lid/usta-logs` (`ade-host/src/start.rs`), and the worker is `usta-host work --data /tmp/usta-lid …` (`main.rs`). The installed Usta has another data folder and another host.
- **Step 2.** A task with an hour within six hours makes the queue need the Mac "only when plugged" (`queue/need.rs`), the keeper stays awake on power (`awake.rs`), the switch came from the window's outfit (`queue/begin.rs` `wears`), so the keeper asks for the lid and the journal gets `a closed lid brings no sleep while agents work` (`awake/lid.rs` `notes`).
- **Step 4.** Off the charger the lid's own reading of the power says no within a quarter of a minute (`ASKS_FOR_THE_LID_ANEW_EVERY`), the lid is given back; on the charger again it is asked for again.
- **Step 5.** After ⌘Q the host stays, because a waiting task is work (`queue/round.rs`). `kill -9` of the worker: its parent gives the lid back (`parent.rs`, `watches_the_lid`), raises a worker, and that worker holds nothing because no window has spoken to it (`queue/lid.rs`).
- **Step 6.** `usta-host stop --data <folder>` is the third form of `usta-host` (`main.rs`).
- **If it is stuck.** A sleep and a wake make `powerd` write its own answer (`pmconfigd` on `kIOMessageSystemWillPowerOn`, seen in the log of the dev Mac at 18:56:40); a restart starts the mask at 0.

What the paper cannot say is in "What only a real lid shows".

*Decisions taken alone*

- Selector 12 in place of `pmset disablesleep`: see the end of step 1.
- No battery at all, in place of "stop below a level".
- The host obeys only a window for the lid. The price: a host that was raised after a crash holds no lid until a window speaks again.
- A crash of the worker gives the lid back at once. With the lid closed that puts the Mac to sleep, so a crash under a closed lid ends the night until the Mac is opened; it does not leave a lid held with nobody behind it.
- What stood before cannot be read, so it is not put back: without another display the bit is Usta's to set and to clear. A second program that holds the lid the same way (Amphetamine), or a second Usta with its own host, and Usta undo each other; the tooltip of the switch says so.
- The switch stands under System; the live state is one tooltip; the row is shown on a Mac without a lid, where the host does nothing.

*Known issues that came*

- **Not verified on a real MacBook**, see above. The recipe is in issue #96 (Б-48). The one line that was never run is `IOConnectCallScalarMethod` in `ade-host/src/awake/lid/mac.rs`.
- The request is not an interface Apple describes. An update of macOS may refuse it; then Home says so and nothing else changes.
- Worst case, said in the tooltip of the switch: parent and worker of the host killed in the same moment while the lid is held. Then a closed MacBook stays awake as long as anything keeps it from idle sleep (any assertion of any program does), until it is opened and put to sleep from the Apple menu, restarted, or Usta is started again.
- A worker that hangs keeps the lid up to six minutes: five without a sign and one until the parent looks.
- After a wake `powerd` clears the bit some seconds later, and Usta asks again within a quarter of a minute. A lid closed again in that gap puts the Mac to sleep.
- The states of the lid reach the window on a round of the queue. Home shows them as a tooltip of "Working"; a refusal and a lid not given back are also a notice of the window. The other states (on battery, hot, another display, not read) are seen only by pointing at "Working" while somebody works.
- `Refused` is also said when the mark could not be written, which is no refusal of macOS.
- Between reading the displays and the request lie microseconds: a display plugged in exactly then, while Usta gives the lid back, loses the bit `powerd` just set.
- Not established: what `CGGetOnlineDisplayList` answers under a closed lid in a process without a window (nothing, the built-in panel, or something that is not built in). If it names something not built in, Usta stops asking and giving back until the lid is opened. The owner's recipe looks at exactly this in its fifth step.
- A restart does not keep the bit by the source of xnu 26.5; the kernel of 26.6 is not published. What a logout does to the two processes of the host is not established; at worst it is the case "both killed at once".
- `settings.json` of Usta is not guarded from an agent with a shell; that is true of every setting in it and older than this branch.

*New words in Kazakh, for a reader*

`settings`: `lid_closed`, `lid_closed_does`, `lid_back_with_a_display`, `lid_back_on_battery`, `lid_back_when_hot`, `lid_back_at_rest`, `lid_closed_told`. `home`: `stays_awake_closed`, `lid_on_battery`, `lid_when_hot`, `lid_refused`, `lid_with_a_display`, `lid_unread`, `lid_not_given_back`. `queue`: `power_and_any_lid`. Two sentences in `README.kk.md` (The night; what Usta writes on this Mac).

**Taking Usta out of a project, and its worktrees** (`super/backlog-install-rest`)

- what an agent can do alone of what was left of Б-38, in two passes. The second pass repairs what the review of the first found. Points 2, 10, 15 and 16 of the item are done, 14 is settled; the item lists the rest anew.
- **What `Remove…` must do (the decision of the first pass).** The button went grey with the last line in a settings file, while the line in `.git/info/exclude` stayed for a worktree that still held a settings file. So the press does what its name says, everywhere:
  - A leave of a project is one plan (`Installer::would_remove`): the steps of every worktree of the repository first, then those of the project, the line last.
  - A worktree needs the line in git only when a settings file is still there after its own steps: a file of the person, or one that cannot be read.
  - The button is lit by the plan, not by the settings (`Installer::would_take_something`, remembered in `Grounds`). The window learns this where it looks at the hooks: at the start and after its own leave.
- **Which folder is a worktree of the project (the second pass).** Git is not asked: `git worktree list` calls a stale note a worktree as long as any `.git` stands at its path, which is the very case that hurt. `install/trees.rs` reads both links itself, each from the file it stands in: the `gitdir` note under `.git/worktrees/<name>` and the `.git` file of the folder must name each other. A folder that exists and fails is a stranger: `Steps::not_its_copies`, named in the question, no step goes there. A note whose folder is gone is skipped. A worktree that was moved by hand is not found (the item, point 16).
- **A worktree that is a project of its own.** `Installer::would_remove_but(root, kept)` leaves the worktrees named in `kept` alone and counts their files as a reason for the line to stay. The window passes the other projects when one project is removed. `Remove…` leaves all of them, so the plan of the project covers the worktree and `Installer::would_remove_all` drops the plan of the worktree itself: the question counts every file once, the title counts both projects (`Steps::stands_for`).
- **One leave at a time.** `Installer::install`, `remove` and `Steps::are_done` take a lock first and plan under it: an advisory lock (`flock`) on the shared git folder of the repository, which writes nothing there, so two leaves of one repository wait for each other, in the window and beside the host, and leaves of other repositories do not wait. Where the folder takes no lock, one lock of the process stands in. Removing a file or a folder that is gone already counts as done. Not chosen: a lock file in the data folder, one for everything (a leave stuck on a dead disk would hold every other project) or one for each repository (files that stay for ever).
- **A worktree that fails (the decision).** The first pass stopped before the project. That let one closed worktree keep Usta in the project for ever, with a button that failed on every press. Now every worktree is tried, the project is left, the taking of the line is dropped from the plan when a worktree failed, and the error names the file (`BridgeError::NotChanged`, `cockpit.could_not_change`).
- **What comes back after a leave (the decision on what the review called О3).** The settings row and the question both say before the press that Usta writes its lines again when Claude Code is started there, and tests hold those words. That promise is kept as it is: a leave lasts until the next start of Claude Code in the folder. What was wrong is that the file came back into a worktree without the line that hides it. Now an install into a worktree writes the line into the shared `.git/info/exclude` and notes it with the main folder of the repository (`Shelf::notes_the_line`), so whichever leave finds no settings file left in any tree takes the line and forgets the note. The line belongs to the repository, its note lies in one place, and a worktree that vanishes does not take the knowledge with it.
  - Not chosen: a leave that lasts until the person installs the hooks again. It would change what `Remove…` means and what two sentences of the window say, it needs a mark in the data folder, and the sessions Usta starts would have to be shown as heard without the file. That is a decision for the owner (the item, point 15). The same point names the one way back that no sentence of the window covers: after a restart, a plain terminal in a project Usta was taken out of.
  - The host still calls `ade_git::exclude` after it equips a worktree. It now finds the line there, written with a note, and adds one of its own only where the install into the worktree failed.
- **Thirty days.** The record keeps the time of the start that first missed its folder (`missed_since`) and loses it when a start finds the folder. Missing means `NotFound` on a disk that is there (`ade_project::is_gone`); a disk that is away, a parent that may not be opened and any other answer change nothing. The clock is the argument of `Installer::forgets_folders_long_gone`; the window passes `ade_core::time::now()`.
- **Point 15.** `Steps::are_done` returns the error of the record instead of logging it; nothing is written after it.
- Tests, each seen red:
  - On the code of the first pass (`a6a1578b3`): `copies::a_folder_that_only_an_old_note_of_git_calls_a_copy_is_left_alone`, `copies::a_copy_that_git_knows_by_a_path_from_its_own_folder_is_left_too`, `copies::a_file_of_usta_that_comes_back_into_a_copy_brings_its_line_in_git`, `copies::a_copy_that_usta_enters_alone_hides_its_file_and_takes_the_line_when_it_leaves`, `copies::a_project_and_its_copy_that_is_a_project_too_leave_at_once`, and the three of `long_gone::`.
  - Under a mutant of the new code: `copies::a_leave_that_failed_while_the_line_stays_for_a_copy_still_gives_the_file_back` (the note written before the steps, the defect of the first review), `copies::a_copy_that_is_a_project_of_its_own_is_left_to_its_own_leave` (`kept` ignored), `copies::a_copy_that_cannot_be_left_does_not_keep_usta_in_the_project` (stop at the worktree; the line taken all the same), `copies::the_line_stays_while_the_file_of_a_copy_cannot_be_read`, `copies::the_copies_are_left_first_and_the_line_goes_last`, `copies::a_leave_holds_the_git_folder_of_the_repository_while_another_one_comes` (no lock at a leave; the folder taking no lock), the stranger again without the link back, and the two tests of the line without its note. The test with two threads, `copies::a_project_and_its_copy_that_is_a_project_too_leave_at_once`, was red on the code of the first pass and green once without the lock: it meets by chance, so the lock is held by the other one, which makes a leave stop in the middle of its look by a pipe and asks for the lock meanwhile.
  - `ade-ui`, under mutants: the tests of `farewell_copies::` and `farewell::a_leave_that_changes_no_file_still_says_so`; the list stands in the pull request.
- **The same finding twice (`correct-usta`).** The first review and the second both found the Russian and the Kazakh README behind the English one. `ade-core` `readmes::` now fails when one of the three paragraphs about removal changes without the other two, and when they differ in the number of sentences or in the places they name. It cannot read whether a translation says the same; it stops the change of one file alone, which is what happened twice. The missing picture came twice too: no check was written for it, a picture cannot be asked for by a test that knows nothing of what a person sees; the pictures of this branch are named in the pull request.
- Not done, and why: the line before a project is added (point 1) has no place to stand, the folder is chosen in the dialog of macOS and the project is added at once: where the line goes is a question of the look. Everything about the update lives in `ade-release`, whose tests are not run on this Mac; nothing there was touched. Of the optional findings of the second review these stay, each in the item: the question of `Remove…` says nothing of running sessions (13), a worktree whose file cannot be read is passed over without a reason (14), a worktree moved by hand (16), a bare repository (17), an empty file of the person in a worktree without a record (18), the words of a failed install (19), "loses Usta's lines" said of a file that goes whole (20).
- New in Kazakh, for a reader: `settings.in_copies`, `settings.line_goes`, `settings.folder_goes`, `settings.not_its_copies`, `projects.copies_too`, `cockpit.could_not_change`.

*The parts and their names*

- **A leave is one plan for a project and its worktrees** (`ade-bridge`, `install/plans.rs`, `install/steps.rs`): `Steps` holds the steps of the worktrees and does them first, its own after them, the line last and only when every worktree was left. Whoever asks what a leave does and whoever does it read the same list.
- **The trees of a repository** (`install/trees.rs`): `Trees::of` answers for a folder where the shared git folder is, which folders are its worktrees by both links, which are strangers, and where the note of the line is kept. Nothing else in the bridge reads `.git/worktrees`.
- **The line in git belongs to the repository.** It is written with the first settings file of Usta in any tree, noted with the main folder, and taken by the leave after which no tree holds a settings file.
- **`Installer::would_take_something`**: whether a leave would change a file. The settings button reads it through `Cockpit::projects_to_leave`; `projects_with_hooks` stays what About counts as connected.
- **An install needs its record.** No record of what stood there, no write.
- **One install or leave at a time for one repository**, by a lock on its git folder that the host honours too.

**What was left of install and update** (`cursor/backlog-b38-install-d252`)

- what an agent can do alone of what was left of Б-38 after PR 71.
- **Points closed here:** 4 (UI half: quiet failures and Tool words; `why_no_rights` no longer tells people to move Usta for every folder), 5 (named phases), 8 (host half: `Installer::hides_its_settings` after a failed install into a copy), 11 (words: `.Usta.app.update` named while copying), 12 (resting agents in `Holding`), 14 (unread copies on `Steps` and in the leave question), 18 (`Was::Unknown` + empty → keep `{}`), 19 (shelf path in `BridgeError::NotKept`; no false "cannot hear" when `Health::Installed`), 20 (`gone_in_copies` wording).
- **Left for the owner:** 1 (where to show `would_install` before add), 15 (leave until next Claude vs until Install hooks).
- **Left for a Mac / signing:** 2, 3, 21 and the Mac-only halves of 4/5/11 (`ade-release` integration: finish, hang, host after swap, mark on a full disk).
- **Left as known debt (not closed):** 6 (formatting / read-only rewrite), 7 (`.git/usta`), 8 (ask once about unmarked 0.11 lines), 9 (wall-clock thirty days), 10 (symlink edge cases), 13 (stale Remove knowledge / sessions in the question), 16 (moved worktree), 17 (bare / submodule).
- Proof on this Linux VM: `cargo fmt --check`; `cargo clippy -p ade-bridge -p ade-core -p ade-project -p ade-words --all-targets -- -D warnings`; `cargo test -p ade-bridge --test all leave_truth` (5), `kept_before` (10), `the_line_stays` (2), `--lib` (194); `cargo test -p ade-ui --lib release::` (18); `cargo test -p ade-ui --test all farewell` (14); `cargo test -p ade-words --lib` (1). Mac-only crates (`ade-release`, `ade-host`, `ade-devices`) are proven by pushing the PR head to `super/ci-b38-install` (check.yml); a new commit is required because re-pushing an already-known SHA does not start Actions.
- Merged `origin/beta` after #51 and #79: only conflict was `ade-core` `free_space` helper naming — kept beta's `space`. Pre-merge Mac check green on `5f2b15da5` (run 52709084198).

*The parts and their names*

- **Empty without a record stays.** `Installer::leaves` deletes an empty settings file only for `Was::Absent`; `Was::Unknown` writes `{}` back (`Does::Changes`).
- **Unread copies are part of the plan.** `Steps::unread_copies` holds worktrees whose leave plan failed to be read; `Farewell` counts them as `unread`.
- **Whole-file removal in copies is its own count.** `Farewell::gone_in_copies` vs `in_copies`, words `go_in_copies` / `copies_go_too`.
- **Shelf refusal names the shelf.** `BridgeError::NotKept { path: shelf folder }`.
- **Host exclude goes through the installer when install failed.** `Installer::hides_its_settings` writes the line and notes it; successful install already did.
- **Update phases on `Going`.** `Phase::{Hash, Image, Copy, Trial}` shown while `is_checking`.
- **Resting agents are held.** `Holding::resting` from `Counted`; the restart question names them. `Holding::is_ready_to_restart` ignores resting so a patient wait can finish.
- **Unread copies that are projects.** `would_remove_all` drops roots listed in another plan's `unread_copies` as well as `copies()`; `Steps::stands_for` still counts those unread roots that are projects.

**What the third walk left** (`super/backlog-walk-leftovers`)

- what an agent can do alone of Б-41, and the answer to the review of its pull request. Each point of the item was held against the code first.
- **The words of a task that waits for a copy.** The host gives one reason, `NoSpace`, for a full disk and for twelve held copies, and the version before reads that column, so no new variant. The window tells the two apart with the count of the host itself: `ade_core::copies_held` is one function for both. It counts the copies that are kept (`keep_their_copies`: a task that holds its own, and one a later task still comes to), once for a project and a slot. The host names a copy by the slot of its session. The window does the same for every session it knows and asks the task alone, `QueuedTask::got_a_copy`, only where it let the session go (it keeps eight ended ones): a copy of its own, begun, not failed before the copy was made. The tasks of variants are counted, they left the queue of the window for `ways`.
  - What still differs between the two counts: the order of the news (a task and its session arrive one after the other), and a task whose session the window no longer keeps, which is judged by the task alone. A task that failed while its copy was set up has one; one that failed with `Copy`, `NoSpace`, `Hooks` or `FolderGone` has none; a task stopped while its copy was being made is taken to have one.
  - What the host itself does not count, by the code, not run: a follower that ended and was not looked at after its owner left the queue. Its session has no slot, so nobody counts that copy; the pool refuses at twelve, and the task that begins fails with "No copy of the project was free." instead of waiting.
  - Twelve is the limit of the pool the queue shares with the chats of the person. When their copies fill it and the queue holds fewer than twelve, a task begins and fails with the same words; it does not wait.
  - The words: in the row `all 12 copies taken: look at ended tasks` (236 px in the system font at 13 pt; Russian 243, Kazakh 248; the place is 260), in the tooltip the whole sentence. Measured with `NSFont.systemFont(ofSize: 13)`; the test platform has no real font, so no test holds these widths, the pictures do. When no holder ended: `all 12 copies are in use` and its sentence.
  - On the islands of Home the queue stands in the lane `Ready`, 304 px wide at 1440, and a reason shares its line with the name of the project: about fourteen letters of it are seen (`все 12 копий з…`), as of every reason there. The number is read in the row, the advice only in the tooltip, which says the whole sentence. Seen in a picture of the driver; the lane itself was not changed here.
  - Known, of the host: the queue stands until the person acts when followers that wait for their hand (`Late` with `Start now`, the host that was down, the pause) keep the copies of owners that were looked at. And a ring that could not be before: a follower waits by its rule for a task that needs a new copy while all twelve are kept for such followers; it takes twelve chains made on purpose.
  - Tests: `ade-core` `queue::tests::sharing::a_copy_is_counted_once_for_its_project_while_somebody_holds_it`, `…a_task_tells_whether_a_copy_was_made_for_it`; `ade-ui` `queue::copies::tests::` (five), `queue_told::a_task_that_waits_for_a_copy_says_all_of_it_in_the_tooltip_of_its_row`.
  - `NoSpace` on a task that failed comes from the pool only (`queue/begin.rs`, `not_ready`: `PoolFull`, `PoolKeeps`), never from the disk, so its words speak of copies. Test: `queue::words::tests::a_task_that_found_no_copy_says_so_and_not_that_the_disk_is_full`.
  - Whether the limit of the project should hold for the queue is still the owner's to decide, the item says how.
- **A stash that comes while git is looked at.** The window read the stash and the way of `HEAD` first and the files after. They are now read a second time after the files, by `ade_git::look`, which takes the reading of the files as an argument, so the order cannot be written wrong by a caller; a look during which they changed, or at whose end git holds the lock of its index, says that it does not know where `HEAD` went, which both sides already take as "not known".
  - Measured by the reviewer with a real `git stash` beside looks in a row (unoptimized build, load about 16), looks that remembered the stash as an old one while the edit was still in sight, before and now: a repository of two files 370 and 294 in 300 rounds; 4000 files and one edit 69 and 23 in 150; 4000 files and 400 edits 101 and 5 in 100. From the stash reference to the reset of the file git takes 5.1 ms (median of 60) and holds the lock for the last 0.34 ms, and a look at a small repository is shorter than that: there the look that fits wholly inside one `git stash` is the usual case, not the rest. The other mistake, an edit called kept that was thrown away, did not come once.
  - A look happens 250 ms after the last change of the folder, so it meets a `git stash` only when something else asked for it in those milliseconds.
  - Tests: `ade-git` `elsewhere::a_look_during_which_a_stash_was_made_does_not_say_where_the_edit_went` (through `look`, with a reading of the files that makes the stash; red when the second reading comes before the files), `…a_look_while_git_writes_the_files_does_not_say_where_the_edit_went`, `…a_look_during_which_head_moved_does_not_say_where_the_edit_went`, `…a_copy_is_unsteady_by_its_own_lock_and_not_by_that_of_the_main_folder`, `ade-ui` `cockpit::git::view::tests::a_look_while_git_writes_the_files_does_not_know_where_an_edit_went`.
  - Left: the look inside one `git stash`, cheap to close with "a stash younger than a few seconds makes the look unsteady"; and the disputed case of the item (`stash`, a look, `stash apply`, a look, `checkout -- file`).
  - The price: an edit the person threw away while a look was unsteady stays "Finished, not checked" until the next turn, not until the next look: the question is asked once, in the first look that lacks the edit. It is met by a command of git longer than two seconds, by an `index.lock` a fallen git left behind, and by tools that call `git status` with its lock. The map says so.
- **A test of the window runs git through the helper only.** Twice a test of the window called `git` by itself, without the empty global configuration of `tests/all/support/repo.rs`. `own_git::a_test_of_the_window_runs_git_through_the_helper_only` reads the sources of `ade-ui` and fails on a `Command::new` of git anywhere else; it was red on the test of this branch and on `tests/perf/page.rs`, both now go through `ade-git` or the helper.
- **Not done, and why.**
  - Deleted or only hidden (a new file that left the sight of git): looked into and left. The item proposes to ask the disk whether the file still lies there. A new file the person renamed is gone from the disk as well, and its work lives on under a name the session does not know; the row would say "Answered, no files changed" over living work. It needs, beside the look at the disk, that no new file appeared in the same look. The item says so now.
  - The line of work without a pointer over it: a question of the look, belongs to the islands.
  - The row that "Working" holds for five seconds: a question to the owner.
  - The reading of the last turns at the start: what is missing is a measurement in a real window with a cold disk, which an agent does not open.
  - The walk itself (a second task of the night, a red check, ⌘Q with a queue) was not walked here.
- New in Kazakh, for a reader: `queue.no_copy_yet`, `queue.no_copy_yet_short`, `queue.copies_in_use`, `queue.copies_in_use_short`; changed: `queue.no_space`.

*The parts and their names*

- **`ade_core::MOST_COPIES`**: how many copies of one project the queue holds at most. The pool of the queue, the look of the queue at a waiting task and the words of the window read it from there.
- **`ade_core::copies_held`**: the one count of the copies the queue keeps, for the host and for the window. It takes what names a copy from its caller: the slot of the session.
- **`ade_git::look`**: a snapshot together with a reading of the files, with the stash and the way of `HEAD` read before and after it. `Elsewhere::after_the_files` is not public any more.
- **An unsteady look knows nothing about elsewhere.** It keeps the stash it read and forgets where `HEAD` went; `took_nothing_since` already answers no for that, in both directions, so no caller had to learn a new state.
- **The tooltip of a row of the queue** (`home/queue/task.rs`): the name in the weight of a title and the whole reason under it, made anew at every frame from the state, like `signal::Told`.

**A young stash, a deleted file** (`cursor/b41-walk-leftovers-b26f`)

- the two leftovers of Б-41 an agent can close alone, held against the code of `beta` after 0.12.0 and the notes of `super/backlog-walk-leftovers`.
- **A young stash.** `Elsewhere::after_the_files` in `ade-git` marks a look unsteady when the tip of `refs/stash` was made less than two seconds ago, even when the stash id did not move during the look and git holds no lock. Age is the committer time of the stash tip commit (gix `Commit::time`, the object itself — not mtime of the ref file, so packed-refs are fine) against `ade_core::time::now()` (holdable in tests; no sleep). A clock behind that commit still counts as young (`saturating_sub`). That closes the look that fits wholly inside one `git stash`. `Elsewhere` lives in `crates/ade-git/src/elsewhere.rs`. Tests: `elsewhere::a_look_while_the_stash_is_young_does_not_say_where_the_edit_went` (held clock, including skew), `…a_young_stash_is_known_by_its_commit_even_when_refs_are_packed`; the older look-during-stash test ages the stash with a held clock before the steady look.
- **Deleted or only hidden.** The background git read takes the new files of the last look and any new path a loose edit still remembers as seen, and for those that git no longer shows it asks the disk (so a delete inside the five seconds when git may be behind is still known on the later look). A stale read that will be retried does not replace the stored view, so that evidence is not dropped. `Seen::went_nowhere` lets a former new file count as thrown away only when it is gone from the disk and no dirty path appeared in this look that was not there before (rename to another untracked name, or onto a tracked path). Tests: `looked::an_edit_went_nowhere_only_when_nothing_could_have_taken_it`; window `edit_out_of_sight::a_new_file_deleted_by_hand_holds_no_change`, `…a_new_file_renamed_by_hand_is_not_taken_for_undone`, `…a_new_file_moved_onto_a_tracked_path_is_not_taken_for_undone`, `…a_new_file_deleted_before_git_could_be_sure_is_taken_back_later`; the hidden-file test stays.
- **Left for the owner or another item.** The line of work without a pointer (islands). Whether the project limit holds for the queue. Whether "Working" should hold a row that stopped working. The disputed stash / apply / checkout. A measure of reading the last turns at start in a real window with a cold disk. The walk itself (a second task of the night, a red check, ⌘Q with a queue).

*The parts and their names*

- **`Elsewhere` in `ade-git/elsewhere.rs`:** one place for the stash, the way of `HEAD`, the second reading after the files, the young-stash rule and the lock of this copy.
- **`Looked`:** carries `gone_from_disk` and `a_new_file_appeared` from the background read and the previous view, so the window never stats on the GPUI thread.

**Files that go back** (`super/backlog-go-back`)

- Б-43 is done on both ways.
- **The two losses, shown first.** Both tests hold the lock of the points of the folder, as another program would, so the way back stands between its look at the neighbours and its first write; no test waits for a time.
  - The gap between the two hooks, through the real bridge: `engine::keeper::calls::tests::a_neighbour_between_its_two_hooks_writes_only_after_the_files_are_back`. The neighbour sends the hook that is answered, the files begin to go back, only then comes the hook that tells, and the neighbour asks for a `Write`.
  - Advice, not a bar: `engine::keeper::tests::what_a_neighbour_writes_against_the_warning_waits_until_the_files_are_back`. The neighbour is told `…Change no file now…` and asks to write all the same.
  - With the bar taken out, which is how `beta` stands (`a_call_begins` never refuses), both are red, and so is the one of the session itself: `what the neighbour wrote is gone: "one\n" is left`, three of three tests.
- **The other mutants**, each red in the test named:
  - a call that is being judged does not count as work: `nothing_goes_back_under_a_call_that_was_let_through` (`it went back under a call: WentBack { … written: ["cart.rs"] … }`);
  - a call that was let through does not open the turn: `a_call_that_was_let_through_keeps_the_files_from_going_back_under_it` (`the files went back under a call that runs`);
  - a way back that waits is left waiting by a call: `a_call_made_before_the_files_go_back_keeps_them_where_they_are` (`it went back over the neighbour`) and `way_back::tests::at_once_every_way_that_waits_is_ended_and_one_that_goes_is_named`;
  - the guards look at other neighbours than the engine: the test of the gap, as above.
- A way back of another folder holds no call up: one more line in `a_going_back_in_another_folder_holds_nobody_up`.
- Not held by a test: that exactly one of the two wins when a call and a way back meet in the same moment (see Design, the order). It is read from the code; the two sides cannot be laid over each other in a test without a pause in the product.
- No new word for a person, so nothing new in Kazakh. What the agent is told stays English in the code, as the other refusals of a hook.
- Held by a test now: a call that was let through counts as work before the engine hears of it (`a_call_that_was_let_through_is_work_before_the_engine_hears_of_it`, red when the mark of the call does not travel with the hook).
- What is left for Gemini and for an agent that speaks ACP, and a way back whose task fell and keeps the folder closed until a restart, were Б-44, done in `super/backlog-debts` below.
- **What is left, known and not of this item.**
  - The step of a call that did not run says `Not allowed`, as for every call a guard refuses; why is told to the agent, not to the person. The text cannot be another one without `ade-core` `proof.rs` and `ade-bench` learning it: they know a refused call by these words.
  - An agent that speaks ACP writes without a question when the person has just allowed that very change (`ade-acp`, `disk.rs`, `was_granted`); that write is not asked through the hook and is not held. Its other writes and reads are.
  - The hook of Gemini (`BeforeTool`) is refused the same way, but a call the person has already allowed in the window goes through (`server/before.rs`, `was_given`), and its let-through call is not kept as work until its next event.
  - A command an agent left running in the background after its turn writes when it wants; no hook stands before it.
  - A tool that asks no guard (the quiet ones: reads, searches, the lists of tasks) is not held, and reads while the files go back.

*The parts and their names*

- **A tool call asks whether the files go back** (`ade-bridge`, `engine/keeper/calls.rs`, called from `guards.rs`). The guard of `PreToolUse` is the one place every write of an agent passes, so the bar stands there and not in one more warning. `a_call_begins` first marks the session as calling (`Calling`, counted in `Seen` as work), then looks at the ways back of the session and of the sessions that share its files. One that waits is ended on the spot, a neighbour's as given way, so its person reads `Another session is at work in this folder…`. One that goes refuses the call. The mark travels with the question to the engine (`Looked`) and is dropped when the room has taken the call, so there is no moment in which the session does not count as at work.
- **A call that was let through opens the turn** (`Live::is_let_through`): the turn becomes what the telling hook of the same call makes it a moment later. Without it a session whose guard was answered before its telling hook came would for that moment not be at work.
- **The order on both sides.** A way back looks at who works and only then begins; a call marks itself and only then turns to the ways back. Beginning and giving way are one exchange on the same cell, so of a call and a way back that meet exactly one wins. Before, the way back began first and looked afterwards, and both could have stepped back.
- **One list of neighbours** for the engine and the guards, made in `Bridge::open`. The guards answer from the server, without waiting for the room of the session, so a room that is busy does not let a call through.
- **How it fits the rule that Usta sends an agent nothing of its own.** A refusal is the answer to a hook the agent itself asked, the same kind as the bar on a device window from the shell or on an agent the reserve stopped; nothing is typed to the agent and no `OwnWords` is made, so `ade-host/tests/all/ways.rs` and the list in `docs/VISION.md` stay as they are.
- A test of the crate reaches the neighbours of a running bridge (`Bridge::neighbours`, `Neighbours::stands_on_its_way_back`, both only in tests): it waits until the way back has begun, which is after its look at the neighbours.

**The rest of the way back, and tests that were missing** (`super/backlog-debts`)

- A yes of the person lifts no refusal of a guard for an agent of another make: the ban of a window of a device and a stop of the reserve stand after it (`before::a_yes_of_the_person_lifts_no_refusal_of_a_guard`, red when a yes lifts refusals again).
- **Б-44 is done.**
- **Gemini, two things.** `server/before.rs` took the verdict as one reason and let `was_given` lift it whole. It now keeps the two apart: a refusal stands, only the question is answered by an earlier yes. That is wider than the files: a halt (`Halts::stops`) and the ban on a window of a device were lifted by a yes too. Decided alone: a yes is given to a question, and at the time it was given none of these refusals stood, or the person would never have been asked (`ade-acp`, `Question::decides` returns `Refused` before it asks). The mark of the call (`Calling`) was dropped with the verdict; it is now kept under the session (`server/passed.rs`) and travels into the room with the next hook of that session, event or question, where it is dropped after the event is handled. Until then `Neighbours::is_at_work` says yes. A session that ends tells `SessionEnd`, which takes the mark; a session that has left the neighbours is not asked at all.
- **ACP.** `Life::writes` skipped the guard when `Yes::takes_the_change` knew the change. It now asks `PreToolUse` in both cases (`Question::after_a_yes`): a refusal is a refusal, a question of the guard is not asked twice. The call is also let through the room that way, so it counts as work like a call of Claude Code.
- **How the ACP write is held.** The test stops the agent with `Bridge::halts`, the one refusal a test of another crate can set at a moment it chooses: the card is on the screen, the halt comes, the person says yes, the file stays as it was and the agent reads the reason; on the code before, the file was written (`left: "fn sum() {}\n"`). That the same question is refused while files go back is held in `ade-bridge` by `a_neighbour_between_its_two_hooks_writes_only_after_the_files_are_back`: `Speaker::asks` and the hook of Claude Code are one function, `Shared::is_asked`. `no test:` the two together in one run. From outside `ade-bridge` nothing tells when a way back has begun, and a call that asks while it waits makes it give way, so such a test would wait for luck.
- **The way back ends on drop.** `WayBack::ends_with` gives a `Walk` that closes the way when it is dropped; the task of `Live::go_back` owns it, `ends()` is private. The test lets a listener of the bus fall on the row `WentBack`, which is inside the task after the files are back and before the end: on the code before, `a way back that fell still counts as going`.
- **Seen red, each on the code before its repair:** the four tests above. `cargo test -p ade-bridge --lib keeper`: `16 passed; 3 failed` before, `20 passed` after.
- **The count of copies in the host has a test of the host.** `same_copy::a_copy_kept_only_for_a_task_that_is_to_come_makes_the_thirteenth_wait`: twelve tasks are done in twelve copies, the person has looked at the first, a task that follows in its copy has not begun; the thirteenth waits with `NoSpace`. The twelve are written into the store before the host starts, so no agent runs and the test takes a tenth of a second. Seen red with the count `round.rs` had before pull request 69 (only tasks with `holds_its_copy`): `left: (Preparing, None)`, the task began for a copy the pool does not give.
- **Four things of pull request 71 that no test held.** Each new test was run under the mutation of the reviewer and seen red, then the code was put back.
  - `r11b`, the line of git goes before the settings file: `leave_rest::a_leave_that_fails_at_the_settings_file_has_not_taken_the_line_in_git`. The folder `.claude` is closed, the leave fails; under the mutation git sees the file of Usta, `left: "?? .claude/settings.local.json\n"`.
  - `n16`, the note of the line at the main folder is not forgotten: `leave_rest::a_line_the_person_writes_after_a_copy_left_is_not_taken_for_ustas`. A copy Usta entered alone leaves, the person writes the same line by hand, the main folder becomes a project and leaves; under the mutation the line of the person is gone with it.
  - `nu3`, a leave without a question: `wiped_hooks::a_press_that_finds_nothing_to_take_out_is_no_leave`. The press finds nothing and says so; a terminal opened in the project afterwards still brings the hooks. Under the mutation the project counts as left and the test ends with `timed out waiting for the hooks to come back`: this one test is red by its limit of waiting, there is no earlier sign that hooks will not come.
  - `nu4`, a project that goes also leaves its copy that is a project of its own: `farewell_copies::a_project_that_goes_reaches_into_no_copy_that_is_a_project_of_its_own`. The window writes the lines back at once, so the files tell nothing; the folder `.claude` of the copy is closed instead, and under the mutation the person reads a notice about a folder nobody asked to change (`left: ["They do nothing without Usta. …"]`, `right: []`).
- **The lock of the git folder has a limit.** `install/before.rs`, `Alone::at`: the lock is tried every 10 ms and given up after `LONGEST_AT_THE_DOOR`, ten seconds by `ade_core::time::now`, with `BridgeError::Held`. The holder is another Usta and holds for milliseconds (60 leaves of a project and its copy at once take 1.4 s in the tests), so ten seconds is a hang, not a wait. A held clock never runs out, as before. The lock inside the process, used where `flock` does not work, has no limit still: `no test:` `std::sync::Mutex` has no timed lock and its holder is this very process. The test holds the folder as another Usta would and moves the clock of the process ahead until the leave answers, in a process of its own; on the code before it ended with `the leave still waits after 20.00000025s`. The window says it with one new phrase, `cockpit.changes_it_elsewhere`, after a leave and after an install that gave up; with the branch for `Held` taken out the notice says `They do nothing without Usta…` and the test is red. The host writes the English error into its journal as before. The queue, when the install into a copy gives up, says what it says for every other failure of that install.
- **New Kazakh phrase for a reader (Б-12):** `cockpit.changes_it_elsewhere`, `crates/ade-words/words/kk/cockpit.toml`.
- **Checked on the development Mac**, on the last commit that changes code: `cargo fmt --all -- --check` says nothing; `cargo clippy --workspace --all-targets -- -D warnings` and the same for `ade-ui` with `driver` end with `Finished`; `ade-bridge` `194 passed` and `453 passed; 6 ignored`; `ade-acp` `60 passed` and `42 passed`; `ade-host` `117 passed` and, on four threads, `198 passed; 2 ignored`; `ade-ui` `1042 passed` and `1939 passed; 1 ignored`; `ade-words` `30 passed`; `ade-core` `feature_map` `8 passed`; `--smoke` prints `SMOKE_OK`. No Mac of GitHub ran the branch.
- **Left, known:** the lock of the points to go back to (`ade-git`, `checkpoint/shadow.rs`) is still taken without a limit, so a holder that hangs keeps a way back going; a way back whose task falls is over now, one whose lock never comes is not.

**The Kazakh list and the rule of "Asks you"** (`super/backlog-reading`)

- **Б-12, the half of an agent.** Issue #156 (Б-12, `backlog:kazakh`) lists for a native reader every Kazakh phrase that is new or changed since the reading: 331 of them (0.9.0: 118, 0.10.0: 81, 0.11.0: 68, 0.12.0: 44, after it: 20), 77 changed and the rest new, each with its English, its Russian, the Kazakh it had in 0.8.0 and the file that says it. It was made by comparing `crates/ade-words/words/kk` with the tag `v0.8.0-beta.35`, not from the lists in the notes and the journals: those lists name the keys of 0.12.0 only and would have left out the three releases before it. The version of a row is the first release that holds the phrase as it stands now. For 8 phrases no file is named: they are said through a list of facts, not by a call of their own. Nobody explained a meaning there. The boundary is the one the backlog names; if 0.8.0 itself was not read, 899 more phrases differ from 0.7.0 and are not in the list. Left for the owner: give the list to a reader, answer the 42 doubtful words. Left for an agent after that: bring the answers in and take pictures of the longest labels at 880.
- **Б-35, the half of an agent.** The rule of "Asks you" was held against the talks of this project on the development Mac: 29 talks, 530 answers that ended a turn, 36 taken for a question. The last line of each of the 36 was read: none is no question (no code, no quotation, no rhetoric); 33 wait for a decision the work does not go on without, 2 offer the next piece of work after one was done, 1 greets at the beginning of a talk. Counted as false, the last three are 0.6 in a hundred answers. What the measure does not see: it reads the text only, while the window keeps "Ready" after edits whose checks passed; a question without a question mark at its end is not counted; some of these turns ended before a notice of a task in the background, not before a person, and their share is not known. The lines themselves stay out of the repository: they are talks of a person.
- **The meter stays in the code.** `signal/question.rs`, the ignored test `the_answers_of_real_talks_that_count_as_questions_are_listed`: `USTA_TALKS=<folder> cargo test -p ade-ui --lib signal::question::tests::the_answers_of_real -- --ignored --nocapture` prints the last line of every answer the rule takes for a question and the count. It judges nothing and asserts nothing; what it takes for an answer that ends a turn is held by `signal::question::tests::an_answer_ends_a_turn_when_the_person_writes_next_and_no_tool_ran_after_it` (seen red with the tool call left out of the reading: the answer before it was counted). Left for the owner: the talks of other projects, which no agent read, and whether an offer of more work is to be amber.

**The open counter** (`cursor/telemetry-b76-e400`)

- Root cause: `told_at` was set only from Welcome or from a What is new dialog that actually opened. Returning users never see Welcome; an update with no news pieces stamped `release_seen` and never called `has_told`, so `owes` stayed empty forever. That matches day/week/month/first stuck at 2 since 2026-12-26 while .dmg downloads of 0.11/0.12 kept rising.
- Fix: Home shows the count line once when `is_to_tell`, then `has_told`. Soft per-version asset after the day marks. Stats page wording and `versions.svg`. `scripts/usage/version.sh` uploads `v<tag>.txt` on each release upload.
- Left for the owner as Б-77: on a real Mac after installing a release with this fix, confirm `day.txt` download_count rises within about an hour, and run `scripts/usage/version.sh` for tags that shipped before this branch if their `v*.txt` assets are missing.

**A cheaper check** (`cursor/ci-speed-7089`)

- Warm full Mac check of run 52714576950 (`super/release-ci-voice-slice1`): cache restore hit in under 40 s; `lint` 354 s (clippy 216 s + clippy-driver 110 s); `crates` 1697 s (compile 259 s, then 1433 s of test binaries one after another); `window` 2071 s (host 168 s, test compile 335 s, `ade-ui` integration tests 1507 s). Wall clock 38 min. The `crates` Mac sat in the queue until `lint` released a runner.
- The same crate tests on Linux took 392 s of sequential binaries. `macos-26` is a 3-core M1 with 7 GB, so the Mac is slower and cannot hold a second copy of the window tests.
- `cargo nextest` runs each test in its own process. This workspace shares one process per crate on purpose, so nextest would slow the suite and fight `ran_in_its_own_process`.
- Cache of the Mac jobs was already a hit. The waste was that only `beta` saved it, so a branch that changed `Cargo.lock` rebuilt every later push, and the Linux `quick` job stored a 3.4 GB `target` that crowded the 10 GB cache.
- Working branches `super/ci-*` already skip the Mac window. Agents that named the temporary branch `super/release-ci-*` asked for the full Mac run of a release branch, about 70 Mac minutes a push.
- After this branch: crate test binaries run with `USTA_TEST_JOBS` (2 on the Mac, 3 on Linux); Mac caches save on `super/**` as well as `beta`; `quick` caches only the registry; a change of the check itself still takes the full Mac run; a Mac crate is tested when it or a crate it depends on changes.
- Cold full Mac check of run 52743722927 (`super/ci-speed`, cache miss on `check2-` keys): `lint` 313 s; `crates` compiled tests in 7 min 14 s, then 44 binaries whose times add to 1258 s and whose wall with two at once was about 1170 s. The crate tests themselves passed (3196). The job then failed in 33 s because the parallel runner asked `cargo test --doc` together with `--test all` for the sharp step. `window` took 3129 s: host 287 s, tests 2825 s (compile 17 min 22 s, `ade-ui` integration 1740 s). Three yard tests failed because the window job exported `USTA_TEST_JOBS=2` and the copied `check.sh` looked for `run-tests.sh`, which the yard does not copy. The window job keeps `cargo test` (`USTA_TEST_JOBS=1`): one `ade-ui` binary is the long pole, and a second copy does not fit in 7 GB. The yard drops `USTA_TEST_JOBS` the way it already drops `USTA_CRATES`.
- Proof is the `super/ci-speed` runs of this branch, cold cache then warm cache, plus a docs-only push that starts no check. Pushing a SHA that GitHub already saw on another branch does not start Actions; the temporary branch needs its own commit.

*The parts and their names*

- `scripts/run-tests.sh` builds the tests once, runs each test binary in the folder of its crate, and keeps the output of each binary whole so the check report can still count `test result`. Doc tests run only when `cargo test` would run them; `--test all` and `--no-run` keep the meaning they have for `cargo test`.
- `scripts/check.sh` uses that runner only when `USTA_TEST_JOBS` is greater than 1, so a person's `./scripts/check.sh` and the release yard keep the old `cargo test` path. Sharp tests stay on that old path: they measure time and must not share the Mac.

**Playbooks and two checks of the lint** (`cursor/lauren-tan-principles-gaps-532e`)

- Completed the principles table in `usta-work/references/principles.md` so every pstack principle has a short Usta rule, including Build the Lever, idempotent operations, migrate-then-delete, outcome-oriented execution, redesign from first principles, attack the premise, stronger prototype comparison, reader load, and separate-before-serialize.
- Added `overnight-usta` with goal, checkable done predicate, isolated worktree, permissions, stop hatch, and a decision-log template plus `scripts/log-decision.sh`.
- Wired `scripts/no-comments.sh` and `scripts/crate-arrows.sh` into `scripts/check.sh` lint; updated the rule → check table and discoverability in `AGENTS.md` / `CLAUDE.md`.
- Made both lint scripts fail closed and portable for macos-26: `no-comments` uses `find`/`grep` (no `rg`), `crate-arrows` reads `cargo metadata --no-deps --offline` (catches table-form and target deps; no `tomllib`).
- Pointed critical-machine proof at the existing exhaustive gatekeeper tests in `ade-mcp`; no TLA+ or Lean model added (large refactor for little gain on this pass).
- Did not edit the backlog or product crates beyond scripts and agent docs.
- Merged fresh `origin/beta` (0.12.0 and later) into this branch with no conflicts; `no-comments` and `crate-arrows` still pass on the merged tree.
- An early beta refresh needed a `free_space` clippy fix on Linux; later `beta` landed the same fix via `space(impl Into<u64>, …)`. A second merge kept beta’s helper and dropped the temporary `u128` form from this branch.
- Release-yard tests that copy the real `check.sh` now install stand-ins for `no-comments` / `crate-arrows` and `only-on-the-mac.txt`, so the yard matches the new lint steps without weakening the real scripts.
- GitHub `check.yml` on temporary `super/ci-lauren-principles` (same tip as this PR plus a paths-ignore trigger) finished green; that temporary branch was deleted after the run.

**The backlog in GitHub Issues** (`cursor/backlog-github-issues-0c56`, `cursor/backlog-team-ideas-406d`, `cursor/backlog-voice-tinyasr-6059`, `cursor/backlog-infographic-draw-8222`)

- The backlog left the markdown lists. Open GitHub Issues titled `Б-<n>: …` hold every item; `docs/backlog/README.md` names the issues, the labels, the numbering and how to close an item. The files `next.md`, `debts.md`, `ideas.md`, `owner.md`, `measure.md` and `kazakh-to-read.md` are gone. Б-42 is issue #130, Б-38 issue #122, the Kazakh reading list issue #156, the closed lid (Б-48) issue #96.
- The ideas of the team are Б-49 to Б-74; the morning report with a closed lid went into Б-48. The voice is Б-75, high by the decision of the owner on 2026-12-30.
- Б-91: a request for an infographic in a session of Usta gave an artifact of Claude Code on 2026-12-30 instead of a drawing in the chat. Read without a live run: `draw_diagram`, `draw_chart` and `draw_picture` are offered and allowed beforehand, and no instruction named the word. The wording came with the second batch of issues; a live proof is missing.
- The next free number is Б-100.

### 0.13.1: the voice by one press (2026-12-31)

The owner used the voice of 0.13.0 and said: holding a key is not comfortable on a desktop, the language should be heard by itself, the words should stand there while one speaks.

**Dictation by one press, with the words and the language as they are heard** (`super/voice-press`)

- Why holding worked badly (0.13.0, beta.40, by the code): a click on the microphone is a press and a release, and a release while the microphone still opened gave a recording of nothing, without a word about it. F4 alone is Spotlight on the keyboard of a Mac laptop, so the key was Fn and F4, both held. Losing the window ended the hold, and the question of macOS about the microphone takes the window. The first press had to be held through a download of 30 MB, otherwise nothing began. The recognizer was loaded from the disk after every release, and the last buffer of the microphone was cut.
- One press begins, one ends; holding is gone instead of standing beside it, because a slow click cannot be told from a short hold. A chord that is kept down repeats itself, and macOS sends no key up while ⌘ is held, so presses within 600 ms of the last one count as the same.
- ⌘D and not F4 as the first key: it is free outside the code editor, needs one hand, and is a command, so the person can change it in the shortcuts. F4 stays.
- The recognizer already could do both other things and was only asked for the finished recording: `tinyasr::Session` gives words while one speaks, `tinyasr::lid` (tinylid, 3.7 MiB, the same pinned revision of the weights) the language. `ade-voice` has a thread of its own for a dictation (`listen.rs`), `follow.rs` decides the language of a sentence and starts the sentence anew in the right one, `shelf.rs` holds the loaded models for as long as the dictation lasts.
- The language counts from a probability of 0.5, asked again with every half second of speech up to eight seconds, and 0.3 when the sentence is over; otherwise the last language stays. Only English, Russian and Kazakh are offered: with Ukrainian and Kyrgyz beside them 9 of 60 Russian phrases were taken for Ukrainian. A pack of 38 MB is downloaded only from 0.5 and two seconds of speech on.
- The hash of `tinylid.bin.gz` on Hugging Face was checked twice: named by the site, and equal to `gzip -9 -n` of the file in the repository of TinyASR.
- Measured on Linux, 4 cores, 160 recordings the project does not keep: 60 Russian and 20 English phrases by RHVoice, 80 Kazakh sentences of real speakers. With a Russian window the language was right 155 times: Russian 60 of 60, English 17 of 20 (the three wrong ones are "Fix this bug" and "Keep going"), Kazakh 78 of 80. With an English window Russian was right 59 of 60, English 20 of 20.
- Measured in real time on 7 recordings: the first words stood in the field 1.1 s after the voice began (median), 2.7 s when the other pack had to be loaded first; after that they changed about every 0.3 s. From the second press to the last text 0.4 s (median), 0.2 s of it are kept for the last word on purpose.
- Two things the measuring found: the recognizer writes "..." after a dictation that ends at once (cut off now), and its last pass can come back empty although words stood there (the words stay now).
- The sound of the microphone is brought to 16 kHz by a filter (`rate.rs`) instead of by taking the nearest samples, so what is above 8 kHz no longer folds back into the voice; a tone of 12 kHz comes through below a hundredth. How much this helps a live voice is not measured.
- A pack that turns out to be damaged is taken away, so that the next dictation downloads it again.
- After the review of the pull request: who leaves the window while the microphone is still opening is not listened to either (two seconds are left for the question of macOS, which takes the window too); a second press during the first download calls it off, so that no microphone opens later by itself; Esc ends a dictation also while a language is on its way; a cursor put right before the dictated words stays there.
- Left as they are after the review: Esc outside the field keeps its own meaning there (⌘D ends a dictation from anywhere); when a dictation fails, the next field shows the reason instead of beginning, because the microphone would most likely fail there too. A second press during the first download has no test of its own, Esc on the same way has.
- A test of `ade-mcp` (`each_screen_streams_only_while_it_is_watched`) fell once on Linux: a phone publishes its picture a moment before it says that it is live, and the test looked in between. It waits for the word now.
- **Not proven:** a live microphone, the question of macOS for it, F4 and ⌘D on a real keyboard. The code for macOS was only compiled. Undo takes the dictated words back step by step, not at once.

### 0.14.0: the screen of a phone (2027-01-01)

The third pass over the open issues, asked for by the owner: everything that needs no hand of theirs. One branch, `super/release-backlog-3` in pull request 178, checked once as a whole.

**The screen of an iPhone on a cable** (`wip/iphone`)

- **Б-82.** `ade-devices/src/phones/screen`. The capture is a process of its own, `Usta --iphone-screen <udid> <name>`, like the one of the simulator: it sets `kCMIOHardwarePropertyAllowScreenCaptureDevices`, asks for the camera, waits for the `.muxed` `AVCaptureDevice` of this phone and sends whole pictures through its pipe. Not over a shared surface: at eight pictures a second a pipe is enough, and the same way runs on Linux with a pretended helper. A fall of the helper is a sentence and a new start after 1, 3 and 10 seconds; after the fourth fall in a minute only `Restart` tries again.
- The rate: at most 8 pictures a second in view, one a second in the background, and only when the picture changed. While nobody looks the capture session is stopped, not slowed down.
- The phone is found by its UDID without dashes, else by its name when only one screen has it. With no match nothing is shown: the screen of a wrong phone would be worse.
- A still asks the helper for a picture taken after the press, in the size the capture gives, and goes to `captures/<session>` as `…-still.png` with a step under the screen, like the pictures of the simulator.
- **The screen of an iPhone is for the person alone.** Which app stands in front cannot be asked over `devicectl`, so the fence of Б-79 (only the debug app of this project) cannot be held. Tools of an agent do not count this screen as a device to act on, `device_start` and `device_screenshot` refuse it. Whether an agent may see it is for the owner to decide.
- Over Wi-Fi the refusal comes before a process starts; with the cable in, the screen comes by itself. The phones are looked for afresh each time an iPhone is brought.
- The words of macOS about the camera name the iPhone now, in three languages.
- **Not proven on a phone (Б-87).** Everything ran with a pretended helper and painted pictures of 1179 by 2556; the code for the Mac was only type-checked. To look at first: that macOS asks for the camera in the name of Usta and with the new words; that the `.muxed` device appears for the helper, and how soon after a plug; that its `uniqueID` is the UDID or its name the name of the phone; that the pictures have the full size of the screen, also after a turn; that a locked iPhone gives the reason and comes back; what a phone does with its sound and its status bar meanwhile; that QuickTime beside it is no trouble; that the capture really stops when Preview is hidden.
- **Known.** After an answer of no in the settings macOS may want Usta to be started again. An iPhone chosen before a restart of Usta shows its screen after Run or a new choice, like an Android phone. A program in the terminal that asks for the camera shows the same words of macOS.

**Live video of an Android phone** (`wip/android`)

- **Б-84, the part that waits for no decision.** Usta reads the video of a phone itself: `ade-devices/src/android/mirror`. It uses the `scrcpy-server` of the scrcpy a person installed, found beside the program (Homebrew, MacPorts, an unpacked release) or named by `SCRCPY_SERVER_PATH`. Nothing is bundled and nothing is downloaded: whether the server goes into the image or is fetched on demand is the decision of the owner, and only `installed.rs` would change for it.
- **The protocol was read, not remembered**: `doc/develop.md`, `Options.java`, `Streamer.java`, `DesktopConnection.java`, `server.c` and `demuxer.c` of scrcpy at v5.2, compared with v2.0, v2.1, v2.4, v2.7, v3.0, v3.3.4, v4.0, v4.1 and v5.0. There are two dialects. Up to 3.x the size follows the name of the codec once, and the flags for settings and whole pictures are the bits 63 and 62. From 4.0 on the size comes in packets of its own, marked by bit 63, and the flags moved to 62 and 61. scrcpy calls its protocol internal and free to change, so a 6.x is refused with a reason instead of guessed at. 1.x is refused too.
- **The version has to match to the letter**, or the server refuses. It comes from the name of the file or from `scrcpy --version`. When both are silent or wrong, the server says its own version in its refusal, and Usta asks once more with that one.
- **The tunnel is `adb forward tcp:0`**, not `adb reverse`: it works over Wi-Fi too, adb picks the free port, and one way is tested instead of two. It is removed as soon as the video is there. The server gets no control socket, no sound, does not wake the phone and changes no setting of it. Touches, keys and text stay with adb and still go through the same hand.
- **Nothing stays behind.** The server is started by a small script on the phone that listens to its own input. When Usta lets go, ends or dies, the input ends, the script stops the server and removes its file. Tested with a pretended `adb` and `app_process`; the script was also run by hand in mksh, the shell of Android, for a lost input, a hang-up and a server that dies.
- **Rate and rest follow the emulator**: at most 60 pictures a second when watched, five a second at the edge, and five seconds after nobody looks the server ends. While it comes back the screenshots bridge. Three starts that fail, then screenshots until the screen is opened anew.
- A touch is measured on `wm size`, laid the way the video lies, because no screenshot measures the screen any more while the video runs.
- **Not proven:** a real phone. That it gives 30 pictures a second, how long the start takes, that `adb` ends the script on a real Android shell, turning, folding, a locked and a protected screen, a pulled cable, phones whose encoder refuses the full size. VideoToolbox decodes a recorded video in a test that only a Mac can run; on Linux it was type-checked only.

**Install, update and leaving** (`wip/install`)

- **Б-38** (issue #122). Each point was held against the code first. Points 7, 10, 13, 16 and 17 were already done in 0.13.0 (`own_layout::`, `far_copies::`, `linked_settings::`, `farewell::settings_see_what_came_into_a_project_since_the_start`) and are unchanged.
- **Point 2, a version that falls early or hangs.**
  - After an exchange at a quit the finisher starts the new version with `--begins` where it now stands. Falling twice there brings the old one back at once. No answer within ten seconds is no proof against it: it stays, and its first start has its guard.
  - A new version writes a pulse: `Pulse` holds a lock on the file `pulse` in the folder of the update and writes its process and a number, first before the store is opened, then every five seconds by a timer of the main thread, until it has stayed. The finisher ends a program only when it holds that lock, the number stood still for three minutes and no arrival is noted. A pulse that cannot be written lets its lock go, and then nobody is ended. The three minutes are the sum of the looks of the watcher, at most a second for each, so a Mac that slept or a watcher that was held up accuses nobody.
  - The process is known by the lock it holds, not by its path: a process number that was given away again can never be ended.
  - Not chosen: ending a new version whose main thread lives but whose history does not open. A person may be working in it.
  - The rule works from the version after this one on for a restart, because the finisher is the old program; after an update at a quit the guard is the new program itself, so it works at once.
  - An old copy that cannot be proven still does not come back, that is the safety itself. New is only that `codesign` that could not be asked is asked three times; a no is a no.
- **Point 3, a host that outlives the exchange.** Nothing was changed. By the code a host of another version is ended when nobody needs it and is kept while an agent lives, in both directions (`link::earlier::tests::`, `firm::a_host_of_an_earlier_schema_goes_as_soon_as_its_agents_have_ended`). Not seen on a Mac.
- **Point 4.** `quit` and `Taken` were returned by the finisher and told to nobody. They are written like every other reason now. `Back::speaks_against_the_version`: these two do not mark the version as refused, so it is tried again. `Taken` after a quiet quit stays untold, that try repeats itself. `Fault::Refused` is every answer of GitHub from 400 on, also of the question which version is newest. An answer 416 to a begun download takes the whole file again; before, `curl` ended with 0 there and every try stopped at the same place.
- **Point 11.** The question and the line of a version that is ready name the folder of its image. A mark or a reason that finds no room deletes the image and is written then: the copy beside the app is already proven.
- **Point 6, the rest.** A settings file that may only be read and holds no line of Usta is not written into (`Ground::LockedSettings`, treated like a link everywhere). This reverses the decision of the first night, which feared for a `claude` typed there: it is not heard, and the page of the project says so. Where Usta already wrote lines before the file was closed, it keeps them true and takes them out as before; to stop there would leave old lines for ever and the queue would refuse the folder.
- **Point 8.** Nothing in the file tells a line of Usta 0.11.0 from one of the person, so the question asks: `Steps::keeps_an_unmarked_line_in_git`, `Installer::also_takes_unmarked_lines`. The answer of the question leaves the line, the button beside it takes it. There is no choice while a worktree needs the line.
- **Point 9** is unchanged: the thirty days are counted by the clock of the wall.
- **How the update was proven without a Mac.** The tests of `ade-release` ran on Linux in a mount namespace of their own with stand-ins for `codesign`, `hdiutil` and `ditto`: all pass but those that ask macOS itself (a read-only image, the version of macOS, the quarantine note, a small disk, a path of a running program). The stand-ins are not in the repository. Real `ditto`, `codesign`, `open` and a real hang of a window were not run.
- **New Kazakh phrases for a reader (Б-12):** `update.refused`, `update.why_refused`, `update.why_ready`, `settings.line_unmarked`, `settings.with_the_line`, `projects.line_unmarked`, `fault.claude_settings_are_read_only`, `sidebar.settings_are_read_only`.
- **Left of Б-38:** the owner's points 1 and 15 and whether a button should delete `.git/usta`; on a Mac: a real hang and a real fall after an update, a host that outlives a real exchange, a full disk, real `ditto`; point 9; a leave with a signed-in Claude Code (13).

**The night, what the drawing of its transitions found** (`idea/queue-transitions`)

- A task that was done fell out of Ready when its agent was ended from outside before Usta let it go, as when the Mac ends every program at once. A walk with 200 sessions showed it now and then, on a Mac and on Linux. Now it is let go and stays Ready; an agent that leaves by itself with no error is still over.
- **Found while the transitions of Б-63 were drawn: a task of the queue was lost.** After a cut, and after a pause, the queue resumed the conversation whenever there was one and said "continue", also when the agent had never been told its task. With the real host and a pretended agent the task ended as done without having been said once (`cut.rs`). Now one place (`talk.rs`) decides: a conversation is resumed only when the task is begun, its word was heard, or the transcript holds it.
- **A task could be told twice.** After two cuts before the first word the host looked at the word planned last, not at the one typed last. It takes the last typed or planned now.
- **A refusal could get lost.** A word the host refused over a line that was breaking, said again over the new one, was answered as heard. The host refuses it again and answers a repeated word with its own number.
- Not proven with a live Claude Code. Known, not repaired: while the line of an open window is broken for over two seconds and the agent rests, a waiting message may be sent by the host and again by the window; read in the code, never seen.

**Measurements and the walk** (`wip/mac`)

- **Б-41, found by the walk: `⌘Q` stopped a night task without a word.** The question counted the agents whose terminal the window held, and a task the queue starts has none there until somebody opens its session. With nothing else waiting behind it Usta left at once and the host stopped the agent: its session stood as failed. With a task waiting it asked, but spoke of the queue only. Now `Queued::has_at_work` counts a task from its start to its check for `⌘Q`, for a logout and for the update (`quit/apart.rs`, `quit/holding.rs`); a task that is still being prepared counts among those that start later. Held by `far_leaving::a_task_of_the_queue_nobody_opened_is_not_stopped_without_a_word`, which is red without the fix.
- **Б-41, the three paths nobody had walked** are parts of `scripts/as-a-person.py` now, with a pretended `claude` that fires the hooks Usta gives it (`scripts/person/night.py`, `night_agent.py`): a second night task, a check that stays red after three tries, `⌘Q` with two tasks at work and one waiting. The window goes, the three are finished without it, and the next window shows them. The walk before a release goes them too (about two minutes more). `as-a-person.py <program> <pictures> night` walks this part alone.
- **Б-41, reading the last turns at the start.** 200 sessions with 8,600 events, the disk emptied with `purge`, the window drawn again and again from its first answer on for 12 s. On a Mac of GitHub (a virtual M1 with 3 cores), a debug build in a window that is not shown, from the question to the drawn frame: with a few sessions median 6.0 to 7.4, 95th 11.7 to 13.9, longest 729 to 986 ms (two runs); with 200 sessions 10.1 to 16.1, 18.4 to 27.1, 628 to 918 ms (four). The longest is the very first frame each time, with 200 sessions and without: the reading itself holds no frame. A frame with 200 sessions costs about twice one with a few. Not the Mac of the owner, and not the frames a display shows.
- **`scripts/measure.sh`** measures on any Mac: `build` once, then `frames` (opens no window), `window` (the published image in a real window, takes the screen for about five minutes), `voice`. `measure.yml` runs it on branches `measure/**`; `…-window` and `…-frames` run one half. All numbers below are of a Mac of GitHub: macOS 26.7, a virtual M1 with 3 cores, a screen of 1024 × 768 at 60 Hz. **None is of the owner's Mac.**
- **Macs of GitHub run with less transparency and less motion.** Until both are switched off there a glass window is drawn opaque and nothing in it moves, so a first measurement showed no cost of the glass at all. The workflow switches them off, and the script says so where macOS still reduces transparency. Whoever takes pictures of a real window on GitHub has to do the same.
- **Б-42, the price of the glass window.** The published 0.13.1, in front, over a desk of moving bars, ten seconds each, twice in turns, on two machines (the two numbers of a cell); that the glass was glass is read from the screen (540 of 576 spots move under `Tinted`, 44 under `Off`).

  | State | Glass | WindowServer, % of a core | Usta, % of a core | Energy Impact, WindowServer | Energy Impact, Usta |
  | - | - | - | - | - | - |
  | no window of Usta | | 9.2; 13.7 | | 10.0; 13.9 | |
  | at rest | Tinted | 15.5; 20.2 | 0.1; 0.0 | 16.5; 21.0 | 0.1; 0.0 |
  | at rest | Off | 14.3; 17.5 | 0.2; 0.0 | 15.2; 18.0 | 0.2; 0.0 |
  | an agent at work | Tinted | 21.6; 20.2 | 2.2; 2.1 | 22.0; 20.7 | 2.3; 2.3 |
  | an agent at work | Off | 18.9; 19.1 | 1.6; 2.0 | 20.1; 19.3 | 1.9; 2.0 |

  `Tinted` costs the window server 8 and 15 % more CPU time at rest, 14 and 6 % with an agent at work, in Energy Impact 9 and 17, 9 and 7 %: under the quarter the item names each time. So `Tinted` stays the default. The desk behind kept its 60 frames a second in every state. Not seen here: the work of the GPU (Energy Impact is made of CPU time and wake-ups, and a virtual Mac has no other source), 120 Hz, a Retina screen, and whether moving or resizing the window jerks to the eye.
- **Б-16, the speed.**
  - Start to the first frame, 0.6.0 and 0.13.1 in turns, five times each (`--smoke` of the published images): after `purge` 2,622 and 2,678 ms, with a warm disk 230 and 238 ms. Four other runs: 4,450 and 4,392, 4,672 and 4,377, 4,524 and 4,027, 4,205 and 4,283 ms cold; 395 and 346, 468 and 352, 414 and 409, 288 and 277 ms warm. Within 10 % every time.
  - Typing in a file of 10,000 lines, 95th of a key: letters 3.37, Enter 2.26, brackets and quotes 2.29 ms. The limit is 8 ms.
  - The tree of 50,000 files, 95th: scrolling 2.57, opening and shutting a folder 4.82, a letter in the palette 11.11 ms. A letter in the filter of Files waits 7 ms at the median for its rows, one of seven waited 70: the search goes in the background and holds no frame.
  - A large diff, 40 files with 400 lines each: redraw 7.9 ms median and 15.2 at the 95th, scrolling 8.2 and 14.8. 0.6.0 on the same machine: 7.0 and 9.7, 8.5 and 17.0.
  - Frames by look against 0.6.0, the first version with looks (the tables above are of an M4 Pro and cannot be held against this machine): the median of 0.13.1 against 0.6.0 is black +3 %, light −7, graphite +4, contrast −4, dala +20, kiiz −3. It decides nothing: the same program measured again differed by 53 % there, so a criterion of 10 % cannot be told on such a machine. `USTA_BEFORE=v0.6.0-beta.30 scripts/measure.sh frames` is to be run on the owner's Mac.
- **Б-75, slice 5.** `Usta.dmg` of 0.13.1 is 59,566,600 bytes, 57,649,455 before the voice, and holds no weights. Peak memory of the recognizer on recorded speech (release build, `/usr/bin/time -l`): 115 MB with one pack and the ear, 190 MB when a second language joins and both packs are loaded, 8 MB for the test program alone. A pack lies in `voice` in the folder of the data and leaves with it (`fetch::a_pack_lies_in_the_folder_of_the_data_and_leaves_with_it`).

Left: the owner's own Mac for all of the above, a live microphone in Russian and Kazakh, the eye on a window that is moved and resized, a stash by hand, and three questions of Б-41 about the line of work, the limit of copies and the held row.

**Motion, Kazakh labels, names for VoiceOver** (`wip/surface`)

- **Б-47, the islands in motion** (issue #94). The plate under the open tab was done in 0.13.0. Every motion of the islands now has its half under Reduce motion: `islands_still::` compares the place of everything a test can see in the frame after an act with its place at rest, once with motion, where they must differ, and once without, where they must be the same. It covers a session that comes, goes, asks and is answered, the plate under a pill, the panel, the second chat and the answered question. The pill, the card, the palette, the question that comes, the tab and the toast had tests of their own.
- The films are reproducible: `scripts/shots/film-island-{pill,card,panel,beside,tab}.txt`. `PLAY` of `scripts/shots.sh` takes a pattern now, so one line in `scripts/shots/plan.sh` of a branch `shots/**` makes just these. A program without Metal cannot record: the driver of Linux says `render_to_image not implemented`, there the frames were read from a virtual screen.
- What the film of the panel showed and no test did: `Slides::carry` lays the chat out in its last width at once and pushes it, so while the panel opened the islands were 480 narrower than their room and stood in the middle of bare glass; while it closed their left edge was out of the window. The words are still laid out once, only the sheets of the chat and of the message box follow the edges (`surface::Stretch`). Held by `islands_still::the_chat_reaches_from_edge_to_panel_while_the_panel_comes_and_goes` and `shell::slide::tests`. The second chat had the same fault and a worse one, its front column was cut at half of the room from the first frame; `Moving::stretch_of_a_half` and `islands_still::two_chats_share_the_middle_without_bare_glass_while_the_second_comes_and_goes` hold it. In the same frame the head of the chat stood 88 points beside its column, because it was measured with the width of the frame before; the shell now tells the chat its new width with the turn.
- The film of the tabs showed two bright words at rest: a chosen tab had no hover style, so GPUI did not hear the pointer leave it and coloured it as hovered once it was not chosen any more. A chosen tab keeps the style now. Seen in the film before and after, no test holds the colour of a word.
- **Б-12, Kazakh** (issues #108, #156). `scripts/kazakh-to-read.py` rebuilds the list for the reader from the tags: since `v0.8.0-beta.35` 587 phrases, 82 of them changed (0.9.0 118, 0.10.0 81, 0.11.0 68, 0.12.0 44, 0.13.0 262, 0.13.1 14), and 21 whose English or Russian changed while the Kazakh stayed. It gives the same numbers as the list of 29 December for the releases that list knew. It judges no word. `labels_fit::` opens fourteen places in the three languages at 880 wide, short and tall, and fails for a phrase of Usta that is cut, a control narrower than its words, one that leaves the window and two that lie on each other. Its letters are all as wide as 0.6 of the size, wider than those of macOS on average, so it is strict and not a picture of the real font.
- **Б-21, names for VoiceOver** (issue #134), what a machine can do: `spoken_names::` reads the whole accessibility tree of Home, a chat, Changes, Settings, Preview and the dialogs, and fails for a button or a field without a name; a hint in an empty field is no name. It found none. A thing that is clicked and has no role is not in that tree and is not found this way.
- Quit with an agent at work: `quit::request` never unfolded the window, only the event of the Dock and of the system did. `quit::system::tests::a_folded_window_comes_up_with_the_question_by_every_way_out` holds all ways and that Cancel leaves the agent. That AppKit really unfolds the window needs a Mac.
- **Б-91** (issue #90): the instructions of the server have 2,048 characters, all in use; two half sentences about devices made room for «рисунок» and «сурет». No live agent was asked.

## Known issues

Gone through against the code on 2026-12-26, on 2026-12-28 for 0.12.0 and on 2026-12-31 for 0.13.0 by what the notes of their branches named: what was repaired is gone from here, what is known and alive stands in one line each. The reasons and the numbers of what came with a release stand in its section above.

**To repair**

- Pictures under `captures/<session>/` go by age (30 days) and not with their session.
- Patches in `.git/usta/reverted/` are pruned only when something is reverted again.
- A push by hand does not pause the repair of a PR, a message does.
- The window and the host each ask the server about a PR that Claude mends.
- A selection in the terminal stops at its edge.
- In a diff a text over several lines (`"""`, a backtick) has its colour only on its first line, unless the hunk begins at the first line of the file. A hunk that begins inside a comment starts as code.
- Reports of `/loop` and of Claude Code's own schedules look like messages of the person.
- `Stop` is offered for a commit and a push only: a merge, `Get` and `Discard all` have none.
- A question of several answers with a comma in a label still goes to the terminal: the one line Claude Code takes could not be told apart. Home does not offer such a question.
- The row of a failed agent of the team shows only why; the next step stands on its page and on the plate under the pointer.
- While a commit of four files or more leaves, the heads of its files fly to the rows of the index and may lie over each other for a frame; no test looks there, and `docs/screens/pr.gif` is older than the repair for up to three files.
- The line of a team, the row of a helper and the palette still cut their words; `Answered`, `Stopped` and `Failed` are signs that are cut; the first frame of the tick of a ready session is an empty place.
- The 8 px of a line of Home outside its inner row open the session on a click and show no press. The 29 rows that take the kit's plain hover (files, the team, the board, slash commands) have no pressed ground.
- Six dialogs without an entrance of their own (the large picture, the large drawing, the errands) still slide down from the top edge, as the kit does.
- The panel in a window of its own, the window that refuses a second Usta and the title bar of the gallery are not glass.
- A knock-out inside a pane (the foot of the chat, sticky heads, the strips of Preview) is 3 to 4 levels darker than the sheet around it over a bright desktop in the dark look, and as much lighter over a dark one in the light look. A second chat that closes is still a strip of its sheet's solid colour for its 360 ms; the side panel leaves as an island.
- Install and update, what is left of Б-38: a line in `.git/info/exclude` from 0.11.0 or earlier reads like one a person wrote and stays; the thirty days are counted by the clock of the wall; a read-only settings file is written through; a worktree moved by hand is found only beside its old place or beside the project; after a restart a plain terminal in a project Usta was taken out of brings its lines back; the halves that live in `ade-release` wait for a Mac.
- A leave of a project in a folder made by `git init --separate-git-dir` does not know its worktrees and says so. What is in `.git/usta` is never deleted by Usta; whether a button should is the owner's to decide.
- The lock of the points to go back to (`ade-git`, `checkpoint/shadow.rs`) has no limit: a holder that hangs keeps a way back going. The step of a call that was refused while files go back says `Not allowed`, without the reason.
- The queue: a follower that ended and was not looked at after its owner left the queue is not counted among the twelve copies, so one task may begin and fail with "No copy of the project was free."; the copies of the person's own chats fill the same pool. Whether the limit of a project holds for the queue is the owner's to decide.
- A message sent into a running turn that Claude Code takes and then loses is not told to the person.
- `@src/lib.rs:42`, a path without a space, is only read as words by Claude Code: it opens the file itself and attaches nothing.
- An update from 0.11 to 0.12 or to 0.13 opens no "What is new" of their own: `news/told.rs` has no piece for these two. The row in About tells them.
- An empty lane of Home keeps its room; a long line in a narrow lane is cut, its whole text is in the tooltip or for the screen reader. In the smallest window the island of the command takes 60 of the height of the lanes.
- The sheet of a question is as wide as the chat: about 1200 × 300 of even warm at 1440 without the panel. To be shown to the owner. In the light looks the line of the state at the foot of the chat is seen as a faint band over a dark desktop.
- On the morning after a night with a failed step the sentence of Home counts that step and the strip and the capsule do not, on purpose.
- For a moment the window may show an ended session beside the agent it has just started; a change of title, mode or effort older than the stamp of the bridge is lost, now with an answer that puts the window right.
- The first start keeps the whole strip; which doors belong there is the owner's to pick.
- A commit in `ISO-2022-JP` is shown with its control signs; `ISO-2022-KR`, `ISO-2022-CN` and `HZ-GB-2312` are read as before.
- The table `session_signs` was made outside the numbered steps of the schema, so that 0.11.0 still opens the file. The next numbered step of the schema must reckon with it: the table may be there already, so that step makes it with `IF NOT EXISTS` too, or leaves it alone.
- When the sign of a session cannot be written, the person sees a message about a change to a session, an act they did not do. Archiving a session and removing a project leave the rows of their signs; deleting a session takes its row.

**Limits of what Usta can know**

- "Asks you" was held against 29 real talks of this project: 36 of 530 last answers count as a question, none falsely, three of them offer more work or greet. Talks of other projects were not read; whether an offer of more work is to be amber is the owner's to decide.
- After an agent committed and edited the same file again, a commit of that file by the person in their own terminal leaves the word about the tests at the first commit.
- Which of several agents has which task is told only when Claude Code tells it, at their return.
- A subagent that writes to the main agent may be told twice (seen only with made-up events).
- A question that only the terminal shows is known by its shape; one of an unknown shape calls nobody, and a message that is not answered within 6 s is called not taken.
- A cycle of modes with a fifth one (`Bypass`) is not handled; the picker follows what Claude Code reports. Until the first prompt it shows the mode the session was started with.
- In a folder without git a file changed by a shell command is no edit, so the turn ends idle.
- What a person changes while the agent works counts as the agent's; what the agent changes in the first moment after it went on by itself may count as the person's and is left alone.
- Edits from before the marks at the end of a turn existed are said to be nobody's.
- Sessions that an earlier Usta already marked as stopped keep that mark, also those of the update from 0.8.0 itself: the old host ends its agents the old way once more.
- The first point of a large repository may be late; it is marked so.
- The name offered for a commit is made of the messages that are read, so in a very long chat it may name the last task.
- The deeds a return cannot take back are read from the part of the chat in the window.
- Whether Claude Code tells of Escape while the checks of a turn run was never seen live. If it does not, a task of the queue says "the checks did not run" and not that the person stopped it.
- A command an agent left running is named at quitting until its next `Stop`.
- While the transcript of a session cannot be read, a change of its folder or branch is dropped.
- Settings of a company are read from files; profiles of a device management are not.
- Only the agent Usta starts gets the tools of Usta, `claude` typed into a tab does not.
- The sleep of the Mac counts as work in the team, and a team woken after hours has short bars.
- Reduce transparency and Increase contrast of macOS are read when Usta starts and when its window comes to the front: a change made while Usta stays in front is seen at the next activation.
- `Answered, no files changed` over an edit that was undone is weaker than the truth in these cases, which read `Finished, not checked`: after a restart (what git showed is not kept), a new file that is gone while another new one came in the same look, a repository whose log of `HEAD` is off or empty, any stash made anywhere in the repository since git last showed the edit. A look at a folder whose stash is younger than two seconds, or whose index is locked, is not taken as proof, so an edit thrown away in that moment keeps `Finished, not checked` until the next turn. The disputed case is a stash, a look, `stash apply`, a look, `checkout -- file`. `--assume-unchanged` and `--skip-worktree` are not seen. A folder reached through a link is not recognised.
- After a restart a turn of more than 600 events is not read, and its row says `Finished`; until the reading is over, every row says `Finished`.
- `Will collide`: when the change that collides is the person's own, the last session that edited the file is still named. Usta does not know which commit belongs to which session.
- An agent of a team that woke before the history was given to the bridge stands in a team of its own, without a task, for that one wake. The window shows the team of the last eight turns that had a crew. A wake after a real restart was not seen with a real Claude Code.
- A revert in a folder that two sessions share stamps the proof of the session it was asked in; the other one learns of it only when its proof is read again and the file is one of its own. Read, not held by a test.
- A list that holds a ready row under `Working` for five seconds under the pointer does so on purpose; whether it should is left to the owner.
- Sessions from before 0.12.0, and sessions the queue begins at night with no window open, wear the sign their id gives and may look like a neighbour; more than six living sessions share colours. Two windows that begin sessions at the same instant could give the same colour, the first one kept wins. A colour changes before the person's eyes only if the request to keep it did not arrive: then the next start gives the sign of the id.

**The guard and secrets**

- It reads the words of a command: a script written earlier, a git alias, an archive that is unpacked and run, and files `gh release download` saves without a name are not seen.
- What `ask` does in the mode that skips every permission was not tried.
- A value shorter than 8 characters, encoded or cut into parts is not recognised as a secret; a longer value of a private file is hidden also when it is none.
- An old history may hold text an agent typed on a device before `c4505d9`; deleting the session deletes it. The copy from before the last update keeps a deleted session for up to 30 days.
- Hooks that came in an archive are not asked about: they run at a commit, a push, a merge or a new worktree, as in every program of git.
- An agent and the person's own terminal call git with the settings of the folder.
- An agent that fetches the log of a check itself marks its session, and at night its next command waits.
- Any program of the same person can write `bridge/endpoint`, as it can write every other file of theirs.
- A `claude` typed into a terminal session right after its `.claude/settings.local.json` was wiped has no guard until Usta looks at the folder again; tabs "Claude Code" in the panel are heard by nobody.
- An agent a Usta before 0.8.0 started has the hooks only from the file. The line that brings them was not tried in fish.

**Merges and worktrees**

- With git older than 2.38 the result of a merge is not known before, and no guard of a merge stands.
- What a person writes in the milliseconds between git's look and its writing, or while a check runs its own `git reset --hard`, is lost as with git in a terminal.
- A check that puts files of the merge back without a reset, or in a project without a log of HEAD, is taken for a disturbance; the files stay.
- A program that works under a lock it has closed (JGit), and git in a container or on another Mac, are not seen. An empty `MERGE_HEAD` is moved aside for 5 s.
- When Usta ends in the 2 ms git stands still, git stays so; `kill -CONT` wakes it.
- A list of 20,000 files to bring into a worktree takes seconds, and the pool is locked meanwhile. A disk without hard links refuses new files by name.
- Worktrees that stand already get the files of "Bring them along" when they are given out again, and a running agent does not know of them until it looks.
- A server that neither reads `PORT` nor says its address is not found in a worktree (`$USTA_PORT` in the command helps); one the agent started itself makes Run take the next block. Cookies on `localhost` do not know ports.
- The branch and the diff of a session are frozen when it ends; an edit of its last moment may be missing.

**The window**

- `⌘V` and a promised file that is dropped are read on the main thread by GPUI: an app that hangs holds the window. A promised file of a real app was never dragged by hand here, nor one that is handed over only during the drag.
- A menu goes at once: the kit draws nothing after it has closed.
- In the tree of commits the lines beyond the fifth share a lane.
- A history that was found broken begins anew from what the window holds: the last 450 to 600 events of a chat aside.
- A report of an agent beyond the last 64 gets its price only in the statistics, one beyond the last 256 a block of its own.
- A width that changes while a full-screen program runs is tidied after it ends, and after Resume the terminal is laid out for 80 columns until Claude Code draws again.
- Option is Meta in a terminal until it is turned off in Settings.
- Runtime reads requests from the visible screen of Run only (`METHOD /path status`).
- A change of `.ade/config.toml` from outside is noticed when the project is opened.

**Devices**

- Never tried live: an iPad, any Xcode but 26.4.1, any iOS but 26.4, any Android but API 35, several real devices of one kind at once, a display of 120 Hz.
- **No real phone was ever on the cable** (Б-87): everything about phones ran against pretended `adb`, `devicectl`, `ioreg`, `xcodebuild` and `flutter`, with answers written from documentation. An Android phone is a row of screenshots and takes plain Latin text only; an iPhone has no picture, no touch, no erasing, no permissions and no film.
- The guard of the shell does not see a script file that holds `flutter run` or `gradlew installDebug`, nor an iPhone that is only in the same Wi-Fi. A flavor with an id of its own is a warning, because it cannot be told from the app of another project.
- A host that an earlier Usta started tells nothing about cards: until it is replaced, every change of an agent on a phone is refused.
- The picture and the touch of a simulator use private frameworks of Xcode; when they change, Usta falls back to AXe and then to screenshots.
- A finger may stay down on an emulator Usta did not start, after a SIGKILL. A simulator the person restarted may be shut down at quit. A simulator of a killed Usta goes off at the next start.
- A page in Safari stays below two steps a second. Text size does not enlarge a page in the browser of a phone, and its language cannot be set.
- In `auto` Claude Code holds single presses back for about 3 s, lists of steps not.
- A touch of the person on a text field of an emulator counts as a pen.
- Letters outside ASCII reach Android through the clipboard, which needs the live screen.
- The budget of screenshots stops a careless agent, not a determined one: it opens the runs itself.

**Not measured, not seen**

- **The switch for the closed lid is off and was never proven on a real MacBook** (Б-48, recipe in issue #96). macOS may refuse the request or say yes and do nothing, which Usta cannot see. If the host and its parent are killed in one moment while the lid is held, a closed MacBook stays awake until it is opened and put to sleep, restarted, or Usta starts again. Another program that holds the lid the same way and Usta undo each other. The rest is in its section above.
- The voice with a live microphone in Russian, Kazakh and English, the question of macOS for it, ⌘D and F4 on a real keyboard (0.13.1, Б-75). What was proven is the recognizer on recorded samples.
- `Ctrl+X Ctrl+S` into a running turn, the price of MCP servers with a plan of one's own, a drawing in answer to "infographic" (Б-91), a leave with a live session, the page of GitHub that opens filled in: none was seen with a real, signed-in account.
- A real iPhone and a real Android phone (Б-87): the picture of both, the question of macOS for the camera, how many pictures a second scrcpy gives, that its server really ends on the phone (0.14.0).
- What the glass window costs at 120 Hz, on a Retina screen and in the work of the GPU, and whether a window that is moved jerks to the eye. On a virtual Mac of GitHub `Tinted` cost the window server 6 to 15 % more (Б-42). The frames by look against 0.6.0 on the Mac of the owner (Б-16).
- A real hang or fall after an update, a full disk, real `ditto` and `codesign` in the exchange (Б-38).
- The timed budgets of `tests/perf` for the motion of 0.12.0: they need a release build. The frames of the list while the last turns of 200 sessions are read. A real window with a real second program at the file of the history.
- In a picture: the row with `Stop` over a running hook, the card of several answers, the page of a failed agent with `Ask to start again`. By a person: the menu bar of macOS with "Code" and "Past versions of the file".
- The pictures and films of the README and of `docs/screens/` were taken before the glass window and show the sidebar that is gone.
- The real blurred window, with the colours of the sessions and the warm sheet on it, was seen by nobody. That a sign reaches the store from the window is held with the window's own store (`kept_sign::a_sign_that_was_handed_out_is_the_same_after_a_restart`), not through a host.
- The words of 0.12.0 in Kazakh were written by agents and read by no speaker (Б-12): `panel` `not_on_this_mac`, `not_followed_live`; `team` `nobody_starts_again`, `ask_again`, `again_draft`; `git` `commit_stopped_by_hand`, `push_stopped_by_hand`, `commit_still_runs`, `push_still_runs`, `is_stopping`; `taking` `own_commits`, `join`, `both_change`; `fault` `one_only_answered`, `some_only_answered`, `free_worktrees`, `claude_settings_are_a_link`, `usta_writes_through_no_link`; `settings` `glass`, `desktop_through_the_window`, `glass_clear`, `glass_tinted`, `glass_off`, `written_again`, `leaves`, `go`, `written_anew`, `stay_as_they_are`, `line_stays`, `nothing_to_take_out`, `lines_come_again`; `projects` `its_sessions_and_their`, `files_stay`, `settings_come_back`, `settings_go`, `settings_written_anew`, `settings_stay_as_they_are`, `line_stays`; `sidebar` `settings_are_a_link`; `versions` `glass`, `moves_softly`, `several_answers`; `home` `waits`, `waits_for`; the headline of the release. Those of 0.13.0 are named by each branch in its section above, and with them `versions` `islands`, `by_voice`, `by_cable` and its headline.

**Tests that failed and whose cause is not known**

- `ade-ui` `changes_road::a_commit_of_another_session_is_not_called_ones_own`: once on CI and once in about 150 runs on this Mac; alone it does not fail.
- `ade-ui` `lent_terminal::the_keyboard_stays_in_the_commit_message_when_a_question_ends`: on Linux only; the wait now says which half was missing.
- `ade-ui` `cached_panel::the_caret_of_the_commit_message_blinks`: 3 of 80 runs under a load of 120 to 240.
- `ade-host --test all` under load: one whole run gave 10 failed of 193 (`guests`, `variants`, waits that ran out), the same tests pass alone; `raised::who_stops_all_finds_a_queue_that_waits` was red alone 6 of 6 and green in the whole run.
- The picture of a variant is taken from whoever answers at its port: when its own server dies in its first moments and another program answers there, the picture is of that program. A hold of `ade-release` lives on in a child between its fork and its start.

### Open questions from design pass 2

- Does Escape close the menu Claude Code shows at a plan limit? At an empty prompt it does no harm (2.1.357); the menu itself was not seen.
- "The connection is back" is one plain connection to `api.anthropic.com:443`: behind a proxy it may prove nothing. Nothing is promised, Continue is always there.
- What a closed lid does to the night has to be tried on a real Mac by its owner: the recipe is in issue #96 (Б-48).

## Итог

*Отчёт от 2026-12-20 о первой сборке, дальше не обновляется. Что сделано после него и что открыто сейчас: таблица Phases, Needs the user и Known issues.*

Написано 2026-12-20 после Фазы 7. Всё закоммичено в `main` и запушено в `origin/main`. Фазы 0, 1, 2, 4, 5 и 7 — `Done`; Фазы 3 и 6 — `Partial`, чего в них нет и что для этого нужно от владельца, сказано ниже. Зелёная проверка на последнем коммите с кодом (`d665a18`): `cargo fmt --all --check`, `cargo check --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (533 теста прошли, 0 упало, 5 пропущены намеренно: четыре замера кадров и живой прогон Android-эмулятора) и `ade-ui --smoke` (`SMOKE_OK`, код 0).

### Что работает

- **Окно (Фаза 1).** Сайдбар с сессиями и проектами, Home с блоками «Needs you», «Working», «Projects», чат-вид сессии, правая панель `Changes` / `Preview` / `Terminal`, хранилище SQLite, демо-лента.
- **Терминалы (Фаза 2).** Настоящий PTY с моделью экрана alacritty, вкладки терминалов сессии, Add project с определением стека, New session; сессии переживают перезапуск.
- **Мост к Claude Code (Фаза 3).** Хуки в `.claude/settings.local.json` проекта, статус-строка и транскрипт; живой чат из событий хуков; сообщение из поля ввода уходит в терминал агента; карточки разрешений и вопросов отвечаются из окна; режимы, Resume, уведомления. Проверено на настоящем `claude` 2.1.353.
- **Git (Фаза 4).** Статус и диффы по файлам, Stage, Commit, Revert с копией, Open PR, комментарий к строке в поле ввода, пул worktree с Merge и сборкой мусора.
- **Профили и проверки (Фаза 5).** Настройки проекта, проверки после каждого хода агента через Stop-хук (только из одобренного текста), набор агентов и навыков, Run / Setup, вкладка Runtime, веб-превью.
- **Инструменты для агента (Фаза 6).** MCP-сервер Usta с 15 инструментами, шлагбаум на скриншоты, устройства: веб через headless Chrome и Android через `adb` проверены вживую; живой кадр и QA-карточка в Preview.
- **Полировка (Фаза 7).** Палитра команд `⌘K`, Settings `⌘,`, навигация с клавиатуры, замеры кадров и памяти с исправленной горячей точкой (ревью 40 файлов: 149 мс на кадр → 2,9 мс), сквозные тесты через настоящий хук-скрипт, git и хранилище, и одно улучшение, написанное Claude Code внутри самой Usta (`a3ced18`). Тот прогон показал два дефекта, оба исправлены: обёртка `<pasted_content>` в сообщении пользователя и Markdown-разметка, показанная как есть. Текст агента теперь рисуется как Markdown, но остаётся чужим вводом: открываются только ссылки `http` / `https` и только по щелчку, HTML показывается как написан, картинки не загружаются.
- **Ревью.** Каждую фазу после сборки проверял отдельный ревьюер без моего контекста; обязательные замечания исправлены во всех фазах. В Фазе 7 их было два: `Revert` в `Changes` мог отменить не ту правку, что была на экране, если дифф сменился между отрисовкой и щелчком (исправлено, есть тест, который падал на старом коде), и устаревшие строки этого файла. Повторное ревью одного этого исправления — без обязательных замечаний.

### Что осталось Partial и почему

| Фаза | Чего нет | Почему | Что сделать |
| - | - | - | - |
| 3 | Чат-режим Codex через ACP | `codex` не установлен, входа в ChatGPT нет: адаптер нечем запустить и проверить | `npm install -g @openai/codex` (или `brew install codex`), затем `codex login` и `codex --version`. Сессии Codex во вкладке терминала заработают сразу; чат-ленту для Codex после этого ещё нужно построить |
| 6 | Инструменты iOS | Нужен AXe, он не установлен; драйвер написан по документации AXe и с настоящим ни разу не встречался | `brew install cameroncooke/axe/axe`, затем `axe --help` |
| 6 | Плавная картинка устройства (сейчас кадр раз в 0,7 с) | Потоки через scrcpy и ScreenCaptureKit не построены | `brew install scrcpy`, затем `scrcpy --version`; для симулятора — System Settings → Privacy & Security → Screen & System Audio Recording → включить Usta. Сами потоки после этого ещё нужно построить |
| 6 | Прогон устройства агентом прямо в доке | В доке Claude Code на каждый инструмент Usta сначала показывает карточку разрешения; отвечать на неё может только пользователь | `cargo run -p ade-ui -- <папка веб-проекта>`, запустить dev-сервер, New session с Claude Code, написать «Open http://localhost:<port> with Usta's tools, check that the page shows its title, and report it with verify_begin, verify_check and verify_finish», нажимать `Allow` на карточках `mcp__usta__…`. Без карточек: Settings → `Use Usta's device tools without asking` до старта сессии |

Фаза 7 закрыта как `Done`. Её оговорки записаны в Known issues: измерено время кадра на процессоре, а не кадры на экране (для этого нужно настоящее окно на переднем плане, а проверки здесь экран владельца не занимают); диалоги Claude Code в терминале, о которых не сообщает ни один хук, Usta не видит.

Что ревьюер Фазы 7 не смог подтвердить по репозиторию и что остаётся со слов автора: числа кадров и памяти (он их не перезапускал), то, что `a3ced18` написан внутри Usta, и подробности того прогона.

Необязательное: `brew install coreutils` (команда `timeout` для дымового запуска из `CLAUDE.md`), `brew install htop`. Системные уведомления macOS заработают, когда Usta будет запускаться из бандла `.app`; упаковки в дорожной карте пока нет.

### Как запустить

```
. "$HOME/.cargo/env"
cargo run -p ade-ui
```

Из корня репозитория. Первый раз: `Add project` → выбрать папку → `New session` → Claude Code → писать задачу в поле ввода. Варианты запуска: `cargo run -p ade-ui -- --demo` (сценарная лента, без хранилища и без моста к Claude Code), `-- <папка>` (сразу добавить папку проектом), `-- --data <файл>` (другое хранилище вместо `~/Library/Application Support/Usta/usta.db`). Добавление проекта пишет хуки Usta в `.claude/settings.local.json` этого проекта.

Снимки экрана всех фаз (15 PNG, в том числе ревью из прогона «Usta в Usta» — `phase7-selfhost-review.png`) лежат в `.ade/runtime/screens/` внутри репозитория; папка не отслеживается git.

### Что произошло на машине за время сборки

- **Расход плана Claude.** Живые прогоны настоящего `claude`: в Фазе 3 два коротких промпта, одно возобновление и пробные сессии; в Фазе 5 один короткий промпт с проверками и одна проба на Haiku (около 0,0115 USD); в Фазе 6 три прогона на Haiku (0,0097 + 0,0043 + 0,0083 USD); в Фазе 7 сессия на Haiku 5.5 внутри Usta (8 входных и 4 219 выходных токенов, 71 740 записано в кэш, 308 254 прочитано из кэша; сумма в USD не измерена).
- **Диск.** Свободное место падало до 13 ГиБ. Удалялся только собственный вывод сборки этого репозитория: `cargo clean -p ade-ui` четыре раза (22,2 + 11,0 + 4,7 + 8,5 ГиБ; последний раз после финального push, приложение затем собрано заново и `--smoke` прошёл) и `cargo clean --release` два раза (2,1 + 2,0 ГиБ). В конце свободно 30 ГиБ, `target/` занимает 18 ГиБ. Пробные папки сборочной сессии лежат в системной временной папке и исчезнут при перезагрузке.
- **Эмулятор.** Android-эмулятор запускался четыре раза примерно по минуте и каждый раз выключен; симуляторы iOS не запускались.
- **Настоящее окно.** 2026-12-20 в 05:13–05:15 release-сборка с демо-данными открылась настоящим окном примерно на две с половиной минуты и могла забрать фокус: release-сборка не слушает offscreen-драйвер. Остановлена; в Known issues записано, что смотреть приложение offscreen можно только в debug-сборке.
- **Что не сделано из-за запретов.** Нажать `Allow` на карточке разрешения настоящего агента за пользователя нельзя и не делалось — отсюда незакрытый прогон устройства в доке. Диалог Claude Code о плагине в терминале во время прогона Фазы 7 остался без ответа.

### Проход по дизайну (2026-12-20, после Фазы 7)

Шесть коммитов поверх `9624fe9`: токены отступов, радиусов и шрифтов на сетке 4 px; один набор контурных иконок со значком для каждого инструмента, стека и агента; своя подсветка кода в Markdown, деталях инструментов и диффах (обычном и в две колонки) с полосой 2 px и подкраской 10 %; дышащая метка работающего агента, три точки «думает», плавное появление строк и сворачивание групп, мягкое свечение акцентом, переключатель Reduce motion в Settings (по умолчанию как в macOS); Home по вниманию (Needs you, Working, Ready for review, Idle), ход агента одним блоком, сгруппированная панель поля ввода. Время кадра выросло не больше чем на 0,4 мс ни в одном сценарии, без работающего агента окно не просит ни одного кадра (таблица в Phase 7 state → Design pass). Ревьюер нашёл четыре обязательных замечания, все исправлены в `fa2b76a`; что осталось — в Known issues. Снимки до и после: `.ade/runtime/screens/design-pass/` (`before/`, `after-1/` … `after-5/`, локально, не в git).

### Живой вид, версия 0.1.0-beta (2026-12-20, ветка `beta`)

Акцент — бирюза `#2fd3c1`, выбрана владельцем по снимкам. Метка работающего агента — «угли»: семь точек, каждая мерцает сама по себе. Строка «думает» — глагол ремесла с бликом, секунды хода и действие агента. За Home и сессией по краям еле заметные строки кода: они пульсируют, пока работает агент, и загораются у мыши. Все анимации идут по одним часам с шагом 40 мс. Обзор на 48 сессий стал медленнее на 0,9 мс на кадр (допуск 1 мс), окно без работающего агента по-прежнему не рисует кадров. README, CHANGELOG и тег `v0.1.0-beta` — в ветке `beta`, `main` ждёт слова владельца.
