# Usta — Progress

Source of truth for the state of the build. Update after every milestone. Keep it short.

## Phases

| Phase | Status | Commit | Notes |
| - | - | - | - |
| 0 Bootstrap | Done | `7d8d477` + toolchain | Audit, skills, guides, versions. Rust 1.100.1 installed by the user on 2026-12-19; versions re-checked with `cargo info`; coding and design guides read in full. |
| 1 Walking skeleton and cockpit shell | Done | `fa8b8b0`, `f7dc2d8`, `a49a08e` | `ade-core` (55 tests) and `ade-ui` in the Paradev-style layout (28 tests). Reviewed by `phase-reviewer`: every criterion met, its three required fixes and five of the optional ones are in `a49a08e`. |
| 2 Session terminals | Done | `058e439`, `c15a77e`, `fc4f0a0`, `dd8aad9`, `e04311b` + review fixes | `ade-terminal` (PTY, grid model, input encoding, 38 tests), `ade-project` (stack detection, 8 tests), project order and removal in `ade-core`, and in `ade-ui` the terminal view, session terminal tabs, Add project, New session and the SQLite store behind the window. Reviewed by `phase-reviewer`: pass with one required fix (an ended session with a running terminal was evicted), fixed with five of the optional ones. `htop` is not installed, see Needs the user 6. |
| 3 Claude Code bridge and live chat view | Not started | | |
| 4 Git and worktree pool | Not started | | |
| 5 Project profiles, agent kit and gates | Not started | | |
| 6 MCP server and devices | Not started | | AXe and scrcpy are missing (Needs the user), so parts will be Partial. |
| 7 Polish and dogfooding | Not started | | |

Status values: `Not started`, `In progress`, `Done`, `Partial`.

## Current focus

Phase 2 is done and reviewed. Now Phase 3 (`ade-bridge`: hook endpoint, hook installer, status line, transcript, live chat, composer into the PTY).

How to run: `cargo run -p ade-ui` opens the real store in `~/Library/Application Support/Usta/usta.db`; `--demo` plays the scripted feed with no store; `--data <file>` uses another store; folders given as arguments are added as projects; `--smoke` never opens the user's store.

Working notes for whoever resumes:

- `cargo` is not on `PATH` inside agent shells; start every command with `. "$HOME/.cargo/env"`.
- First full build of GPUI Kit took 1m 15s and `target/` is about 2 GiB.
- Verified GPUI Kit facts are collected in `.ade/docs/api-notes.md`; read it before any UI code.
- Look at the app without taking focus: build with `--features driver`, then `GPUI_KIT_DRIVER=stdin GPUI_KIT_DRIVER_SIZE=1440x900 target/debug/ade-ui < script.txt` with `wait <ms>`, `click <x> <y>` or `click id:<element id>`, `type <text>`, `screenshot <file.png>`, `quit`. Element ids are in `crates/ade-ui/src/ids.rs`.
- `ade-ui` is a library plus a thin binary so that window tests can build the real `Shell`. Shared window-test helpers are in `crates/ade-ui/tests/support/mod.rs`.
- Verified `alacritty_terminal` 0.26.0 and GPUI painting / key / IME / mouse facts are in the two Terminal sections of `.ade/docs/api-notes.md`.
- The driver also takes `key <keystroke>`; `type` goes through the input handler, so it reaches a focused terminal exactly like typing.
- A UI test that runs a real PTY calls `support::use_plain_shell` first: it allows wakeups from the PTY thread (`cx.executor().allow_parking()`), binds the terminal keys and makes sessions use `/bin/sh` instead of the login shell. Tests never start `claude`: they start sessions with `AgentKind::Shell`.
- Test windows are built under the kit's `Root` (`support::open`), because dialogs and notifications need it.

## Phase 1 state

| Region | State |
| - | - |
| Sidebar | Home, search, groups Pinned / Working / one per project, collapsing groups, Needs-you dot, diff or age as meta. Live on demo data. |
| Home | Inbox cards with status, one-line activity, task progress, diff, `Review`; Pending toggle; quiet projects with branch, files changed and how the last session ended. Live on demo data. |
| Session view | Chat timeline: prompt bubbles, agent paragraphs, merged one-line tool rows that expand inline, gate rows, permission and question cards, pinned task checklist, usage line, composer. Live on demo data. |
| Right panel | `Changes` with per-file diffs and `Viewed`; `Preview` with surface tabs and the QA card; `Terminal`. Collapsible. |

Placeholders the roadmap allows in Phase 1, each visible in the UI as a disabled control with a tooltip or one quiet sentence:

- Composer send and attach, and `New session`: disabled until the session PTY exists (Phases 2 and 3). The permission-mode picker works against the demo.
- `Commit`, `Open PR`, `Merge slot`: disabled until `ade-git` (Phase 4). `Changes` is built from the session's file-edit events until then.
- `Preview` surfaces and `Terminal`: one sentence each until Phases 2 and 6.
- Data is the scripted demo feed; the SQLite store is tested in `ade-core` and gets wired to the UI with real sessions in Phase 3. Pins live in memory.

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

- 2026-12-19. **How an agent starts.** A session's agent runs as `$SHELL -l -i -c "exec claude [--permission-mode acceptEdits|plan|auto]"` in the project root, so it sees the same `PATH` and environment as the user's own terminal; `Default` passes no flag. Codex is `exec codex`. A plain tab is `$SHELL -l`. The session variables of the Claude Code that launched Usta (a fixed list in `ade-terminal/src/command.rs`) and the alacritty window ids are stripped from the child, so an agent started inside Usta is never mistaken for a nested session. Option acts as Meta; OSC 52 copy is allowed, OSC 52 paste is not.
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

## Needs the user

Each entry: what is blocked, why, the exact command or action that unblocks it.

1. **`cargo` on `PATH` — optional.** Rust is installed in `~/.cargo/bin`. New terminals pick it up; in an already open one run `. "$HOME/.cargo/env"`.

2. **`timeout` — optional.** `CLAUDE.md` runs the smoke check as `timeout 60 cargo run -p ade-ui -- --smoke`. Unblock: `brew install coreutils`. Without it the `perl` form from Decisions is used.

3. **AXe — needed for the iOS accessibility tools in Phase 6.** Unblock: `brew install cameroncooke/axe/axe`, then `axe --help`.

4. **scrcpy — needed for the Android live stream in Phase 6.** Unblock: `brew install scrcpy`, then `scrcpy --version`.

5. **Codex CLI — needed to start Codex sessions.** `codex` is not on the login shell's `PATH`, so New session lists it as `not installed`. Unblock: install the Codex CLI (`npm install -g @openai/codex` or `brew install codex`), then `codex --version`; Usta picks it up on the next launch.

6. **htop — optional.** Phase 2 names `htop` as a check; it is not installed. Unblock: `brew install htop`.

## Known issues

- An ended session leaves the sidebar (it lists active sessions) and stays reachable from Home; reopening it shows an empty chat until Phase 3 restores transcripts.
- Quitting does not warn about running agents yet, and `cmd-q` does not wait for the store to take the last events; the roadmap puts the quit warning in Phase 3 and the flush goes with it.
- Option always acts as Meta in a terminal, so characters that need Option on some keyboard layouts cannot be typed there. A setting belongs to Phase 7.
- A drag that leaves the terminal stops selecting at its edge.
- Nothing in the store forbids two projects with one root; the window refuses the second one, which is the only writer today.
- New session shows where it will run as one line (`Runs in <root>`); choosing a worktree slot arrives with Phase 4.
- `htop` and `codex` are not installed on this Mac, so they were not exercised; `vim`, `top`-style full-screen programs and the real `claude` CLI were (trust prompt, `/help`, `/exit`).
- After a bus lag the cockpit only counts and shows the missed updates; a card or a running row whose update was lost stays as it was until the session is reopened. A resync from the store comes with real sessions in Phase 3.

