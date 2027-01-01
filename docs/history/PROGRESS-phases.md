# Usta, history: the stages, the first build of phases 0 to 7 and its report

Moved out of `docs/PROGRESS.md` on 2027-01-01 as it stood. History: nobody reads this file whole, grep it. Where it says above or below, it speaks of the one file it came from; `docs/PROGRESS.md` → Where the history is names the file of each part. What is open today stands in `docs/PROGRESS.md`.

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
