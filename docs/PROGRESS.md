# Usta — Progress

Source of truth for the state of the build. Update after every milestone. Keep it short.

## Phases

| Phase | Status | Commit | Notes |
| - | - | - | - |
| 0 Bootstrap | Done | `7d8d477` + toolchain | Audit, skills, guides, versions. Rust 1.100.1 installed by the user on 2026-12-19; versions re-checked with `cargo info`; coding and design guides read in full. |
| 1 Walking skeleton and cockpit shell | Done | `fa8b8b0`, `f7dc2d8`, `a49a08e` | `ade-core` (55 tests) and `ade-ui` in the Paradev-style layout (28 tests). Reviewed by `phase-reviewer`: every criterion met, its three required fixes and five of the optional ones are in `a49a08e`. |
| 2 Session terminals | In progress | | `ade-terminal` is being written (input encoding, palette, grid size done as drafts). |
| 3 Claude Code bridge and live chat view | Not started | | |
| 4 Git and worktree pool | Not started | | |
| 5 Project profiles, agent kit and gates | Not started | | |
| 6 MCP server and devices | Not started | | AXe and scrcpy are missing (Needs the user), so parts will be Partial. |
| 7 Polish and dogfooding | Not started | | |

Status values: `Not started`, `In progress`, `Done`, `Partial`.

## Current focus

Phase 2: `ade-terminal` (PTY, alacritty grid as the model, snapshot for painting), the terminal view in `ade-ui`, Add project, New session, and the real store behind the UI with the demo feed behind `--demo`.

Working notes for whoever resumes:

- `cargo` is not on `PATH` inside agent shells; start every command with `. "$HOME/.cargo/env"`.
- First full build of GPUI Kit took 1m 15s and `target/` is about 2 GiB.
- Verified GPUI Kit facts are collected in `.ade/docs/api-notes.md`; read it before any UI code.
- Look at the app without taking focus: build with `--features driver`, then `GPUI_KIT_DRIVER=stdin GPUI_KIT_DRIVER_SIZE=1440x900 target/debug/ade-ui < script.txt` with `wait <ms>`, `click <x> <y>` or `click id:<element id>`, `type <text>`, `screenshot <file.png>`, `quit`. Element ids are in `crates/ade-ui/src/ids.rs`.
- `ade-ui` is a library plus a thin binary so that window tests can build the real `Shell`. Shared window-test helpers are in `crates/ade-ui/tests/support/mod.rs`.
- Verified `alacritty_terminal` 0.26.0 and GPUI painting / key / IME / mouse facts are in the two Terminal sections of `.ade/docs/api-notes.md`.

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

## Needs the user

Each entry: what is blocked, why, the exact command or action that unblocks it.

1. **`cargo` on `PATH` — optional.** Rust is installed in `~/.cargo/bin`. New terminals pick it up; in an already open one run `. "$HOME/.cargo/env"`.

2. **`timeout` — optional.** `CLAUDE.md` runs the smoke check as `timeout 60 cargo run -p ade-ui -- --smoke`. Unblock: `brew install coreutils`. Without it the `perl` form from Decisions is used.

3. **AXe — needed for the iOS accessibility tools in Phase 6.** Unblock: `brew install cameroncooke/axe/axe`, then `axe --help`.

4. **scrcpy — needed for the Android live stream in Phase 6.** Unblock: `brew install scrcpy`, then `scrcpy --version`.

## Known issues

- After a bus lag the cockpit only counts and shows the missed updates; a card or a running row whose update was lost stays as it was until the session is reopened. A resync from the store comes with real sessions in Phase 3.

