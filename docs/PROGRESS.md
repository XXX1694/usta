# Usta — Progress

Source of truth for the state of the build. Update after every milestone. Keep it short.

## Phases

| Phase | Status | Commit | Notes |
| - | - | - | - |
| 0 Bootstrap | Done | `7d8d477` + toolchain | Audit, skills, guides, versions. Rust 1.100.1 installed by the user on 2026-12-19; versions re-checked with `cargo info`; coding and design guides read in full. |
| 1 Walking skeleton and cockpit shell | Done | `fa8b8b0`, `f7dc2d8`, `a49a08e` | `ade-core` (55 tests) and `ade-ui` in the Paradev-style layout (28 tests). Reviewed by `phase-reviewer`: every criterion met, its three required fixes and five of the optional ones are in `a49a08e`. |
| 2 Session terminals | Done | `058e439`, `c15a77e`, `fc4f0a0`, `dd8aad9`, `e04311b` + review fixes | `ade-terminal` (PTY, grid model, input encoding, 38 tests), `ade-project` (stack detection, 8 tests), project order and removal in `ade-core`, and in `ade-ui` the terminal view, session terminal tabs, Add project, New session and the SQLite store behind the window. Reviewed by `phase-reviewer`: pass with one required fix (an ended session with a running terminal was evicted), fixed with five of the optional ones. `htop` is not installed, see Needs the user 6. |
| 3 Claude Code bridge and live chat view | Partial | `428dd9e`, `d77cf17`, `a679323` + review fixes | `ade-bridge` (hook endpoint, installer, status line, transcript tail, engine; 35 tests) and in `ade-ui` the live chat, composer into the PTY, mode picker, permission and question cards answered through hooks, Resume, notifications, quit warning with a store flush, history from the store, resync after a lag. Checked live against the real `claude` 2.1.353 (see Phase 3 state). Partial for one reason: Codex chat mode through ACP is not built, see Needs the user 5. |
| 4 Git and worktree pool | Not started | | |
| 5 Project profiles, agent kit and gates | Not started | | |
| 6 MCP server and devices | Not started | | AXe and scrcpy are missing (Needs the user), so parts will be Partial. |
| 7 Polish and dogfooding | Not started | | |

Status values: `Not started`, `In progress`, `Done`, `Partial`.

## Current focus

Phase 3 is built, reviewed and checked live; it is `Partial` only for Codex chat mode. Now Phase 4 (`ade-git`: status, diffs, worktree slot pool).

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
- The driver also runs on a socket: `GPUI_KIT_DRIVER=socket:<path>` and one command per connection (`printf 'click id:composer\n' | nc -U -w 4 <path>`), which lets a check look at a screenshot before the next step. The socket path must stay under about 100 characters.
- A live check with the real `claude` needs a folder Claude Code already trusts; a trust prompt is the user's to answer. Adding a project writes hooks into its `.claude/settings.local.json`, so after a check in this repository remove that file again (it is ignored by git and did not exist before).
- UI tests that need an agent use `support::use_fake_agent`: a shell script in the place of the login shell that records its arguments and `USTA_SESSION` to files and then echoes its input with `cat -v` in raw mode, so `^M` and `^[[Z` are visible on the screen.
- Verified Claude Code facts (hook payloads, decisions, modes, transcript lines) are in `.ade/docs/claude-code-notes.md`.
- A global `cx.on_action` handler runs while the window that got the key is being updated, so it cannot update that window through its handle; wrap the work in `cx.defer` (`crates/ade-ui/src/shortcuts.rs`).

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
- 2026-12-20. **Which session a hook belongs to.** Every PTY of a session carries `USTA_SESSION=<Usta session id>`; hooks inherit it. Claude Code's own `session_id` and transcript path are recorded on the session (`agent_session`, `transcript`, store migration 4) and refreshed on every event of the main agent, so `/clear` and `--resume` are followed.
- 2026-12-20. **Sync and async hooks.** Observed events are `async`; `PermissionRequest` and `PreToolUse` for `AskUserQuestion` are held (timeout 3660 s) and answered with the card's decision. A card answered in the terminal instead closes as `Cancelled` and is corrected by the tool's result. `Allow always` passes Claude Code's own `permission_suggestions` back as `updatedPermissions`.
- 2026-12-20. **Questions are answered structurally**, not typed: the `PreToolUse` hook returns `permissionDecision: allow` with `updatedInput.answers`. A question Usta cannot answer that way (several selectable answers, no options) and a question the user hands over with `Answer in terminal` are released to Claude Code's own dialog: their cards lose the options and keep one button that opens the terminal, the session stays `Needs you` with `The question is waiting in the terminal` until the tool's result arrives, and the result fills in what was chosen.
- 2026-12-20. **Status line.** Usta installs its own only when neither the local file, the project's `.claude/settings.json` nor the user's settings define one. When the user has their own, context usage and the AI title come from the transcript instead.
- 2026-12-20. **Permission mode picker.** For a running Claude session the picker presses Shift-Tab as many times as the cycle needs and shows the new mode at once. Nothing confirms a Shift-Tab before the next hook payload (neither the status line input nor the transcript reports it in time, both checked), so the session keeps two values: `permission_mode` (what was asked) and `agent_mode` (what Claude Code itself last reported, empty between a pick and the next payload; a payload within 250 ms of a pick is not trusted, it may have left before the keys arrived). The cycle is assumed to hold `Auto` until a report proves otherwise: when the reported mode is exactly where the shorter cycle would have landed, Usta learns that this account has no `Auto`, presses again along the short cycle once, and the chat keeps the row that says which mode Claude Code was really in. `Auto` is offered in the picker only after Claude Code has reported it once in this run (the New session dialog always offers it, a start flag is exact). The picker is disabled while a card is open.
- 2026-12-20. **What ends a turn.** `Stop` makes the session `Ready for review` when the turn edited files through Edit / Write, else `Idle`. Agent text comes from `MessageDisplay`, with `Stop.last_assistant_message` and then the transcript tail as fallbacks.
- 2026-12-20. **Composer.** Send pastes the text into the agent's PTY and presses Enter 150 ms later, only from the user's click or Enter. For a Claude session it is enabled only when Claude Code has been heard since this process started (a hook event arrived) and no permission or question card is open: an Enter typed into a terminal that shows a trust prompt or a permission dialog would answer that dialog. The tooltip says which of the two holds it back. Attach opens a file picker and inserts `@path` mentions. The mode picker is shown for Claude sessions only.
- 2026-12-20. **History and lag.** A restored session loads its timeline from the store the first time it is opened; cards nobody answered show as cancelled or skipped. After a bus lag the cockpit re-reads sessions and the open session's rows from the store 400 ms later and clears the missed counter.
- 2026-12-20. **Resume.** `Resume` restarts the session's agent tab with `claude --permission-mode <mode> --resume <id>`; the id is accepted only as 8–64 hex digits and dashes. The Usta session keeps its id, so the history stays attached.
- 2026-12-20. **Quit.** `Quit Usta` in the menu and `cmd-q` ask first while a terminal is running; closing the window asks the same. On quit the recorder is flushed and the endpoint file removed. Quit from the Dock cannot be intercepted by GPUI and skips the question.
- 2026-12-20. **Shortcut bug found by the live check.** `cmd-q`, ``ctrl-` `` and `cmd-n` were global action handlers that updated the window through its handle; during a key press the window is already being updated, so the update failed silently (and `cmd-q` fell through to a plain quit). The handlers now defer the work; `lifecycle.rs` presses the real keys and was confirmed to fail without the fix.
- 2026-12-20. **Dependencies.** `axum` 0.8.9 with `http1` and `tokio` only for the endpoint; `serde_json` with `preserve_order` so a settings file keeps the user's key order.
- 2026-12-20. **Phase 3 review (fresh-context reviewer on `cc5900f..a679323`): eight required findings, all fixed.** (1) Sending from the composer or switching the mode while a card was open could press Enter or Shift-Tab into Claude Code's own permission dialog: both are now blocked while a card waits. (2) The asynchronous copy of a `PreToolUse` event arrived after the held one and reset `Needs you` to `Working`, so a question never notified: while anything waits for the user no event can clear `Needs you`. (3) A question Usta could not answer still showed a working `Continue`: see the questions decision. (4) The installer wrote through a staging file with a fixed name and through links, so a repository that shipped `.claude/settings.local.json.new` (or the settings file, or `.claude` itself) as a link could make Add project overwrite a file outside the project: writes now go through a freshly created, uniquely named file, and a path whose links lead out of the project is refused (links inside the project still work); the same for `.git/info/exclude`. (5) The mode cycle: see the picker decision. (6) `Claude Code is connected` was shown from a stored value: the engine now stamps `heard_at` when events arrive, and the chat says `No events from Claude Code yet` when a running Claude Code has sent nothing 8 s after it started. (7) The endpoint refused bodies over 2 MB, which dropped edits of large files: the limit is 64 MB. (8) A session update published by the window could overwrite a status the engine had just set: for a live session the engine owns status, activity and attention.
- 2026-12-20. **Hook forwarder hardening (from the same review).** The token no longer appears in `curl`'s arguments, where every user of the Mac could read it with `ps`: the script passes `-H @<data folder>/bridge/pass` (mode 0600, folder 0700, both created with their mode, not changed afterwards). The endpoint file holds the port and Usta's process id, and the script exits when that process is gone, so a file left by a crash never sends events to whoever listens on the port later.
- 2026-12-20. **Codex chat mode is postponed, not dropped.** The reviewer's objection is recorded: nothing of it is built, so `Partial` here means "not built", not "partly working"; the ACP client and its replay tests need no Codex binary, only the live check does. It cannot be exercised on this Mac, and the phases that can be verified here come first. If time remains in Phase 7 it is built against a mock ACP agent and stays `Partial` until the user runs it once.

## Needs the user

Each entry: what is blocked, why, the exact command or action that unblocks it.

1. **`cargo` on `PATH` — optional.** Rust is installed in `~/.cargo/bin`. New terminals pick it up; in an already open one run `. "$HOME/.cargo/env"`.

2. **`timeout` — optional.** `CLAUDE.md` runs the smoke check as `timeout 60 cargo run -p ade-ui -- --smoke`. Unblock: `brew install coreutils`. Without it the `perl` form from Decisions is used.

3. **AXe — needed for the iOS accessibility tools in Phase 6.** Unblock: `brew install cameroncooke/axe/axe`, then `axe --help`.

4. **scrcpy — needed for the Android live stream in Phase 6.** Unblock: `brew install scrcpy`, then `scrcpy --version`.

5. **Codex CLI and ChatGPT login — needed for Codex sessions and for Codex chat mode (Phase 3 is `Partial` because of it).** `codex` is not on the login shell's `PATH`, so New session lists it as `not installed`, and the ACP adapter `@agentclientprotocol/codex-acp` cannot be run or verified without it and a signed-in ChatGPT account. Unblock: `npm install -g @openai/codex` (or `brew install codex`), then `codex login` in a terminal and `codex --version`. After that Codex sessions run in the session's terminal tab at once; the chat timeline for Codex still has to be built and checked against the real adapter.

6. **htop — optional.** Phase 2 names `htop` as a check; it is not installed. Unblock: `brew install htop`.

7. **System notifications — optional.** macOS delivers them only for an app that runs from a bundle; under `cargo run` they are dropped (the log says `system notifications disabled: not running from an app bundle`) and only the in-app notification shows. Unblock: nothing to install; they start working once Usta is packaged as `Usta.app` (Phase 7).

## Known issues

- Option always acts as Meta in a terminal, so characters that need Option on some keyboard layouts cannot be typed there. A setting belongs to Phase 7.
- A drag that leaves the terminal stops selecting at its edge.
- Nothing in the store forbids two projects with one root; the window refuses the second one, which is the only writer today.
- New session shows where it will run as one line (`Runs in <root>`); choosing a worktree slot arrives with Phase 4.
- The Shift-Tab cycle of Claude Code depends on the account and its settings. Usta knows two cycles (with and without `Auto`) and learns which one applies from the first mode Claude Code reports after a pick; between a wrong pick and that report (the next prompt or tool call) Claude Code can be in another mode than the picker shows. A cycle with a fifth mode (`Bypass`) is not handled: the picker follows what Claude Code reports and the chat says so.
- Without hooks (or in a folder Claude Code does not trust) the composer stays disabled for a Claude session, because Usta cannot know what the terminal is showing; the terminal tab works as always.
- A subagent's own tool calls appear as rows of the main timeline. Tasks of the checklist are matched by title, so two tasks with the same title show as one.
- A failing shell command was never seen live: `PostToolUseFailure` is handled from the field names found in the binary, and the row shows exit code 1 because the payload carries none.
- Until the first prompt of a session no hook payload carries the permission mode, so the picker shows the mode the session was started with.
- A file the agent changes through a shell command is not counted as an edit, so such a turn ends `Idle`, not `Ready for review`. Phase 4 reads the real git status.
- A second tab with the `Claude Code` preset in the same session carries the same `USTA_SESSION`, so both agents write into one timeline.
- A question with several selectable answers is not answered from the card; `Answer in terminal` hands it to Claude Code's own dialog.
- Right after `Resume` the terminal shows the restored conversation laid out for 80 columns for a moment, until Claude Code redraws it for the real width.
- An ended session leaves the sidebar and is reached from Home (`Resume`, or the project row once it is running again); only the most recent ended session of a project is kept in the window.
- `htop` and `codex` are not installed on this Mac, so they were not exercised; `vim`, `top`-style full-screen programs and the real `claude` CLI were (trust prompt, `/help`, `/exit`).

