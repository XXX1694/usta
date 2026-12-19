# Usta — Progress

Source of truth for the state of the build. Update after every milestone. Keep it short.

## Phases

| Phase | Status | Commit | Notes |
| - | - | - | - |
| 0 Bootstrap | Done | `7d8d477` + toolchain | Audit, skills, guides, versions. Rust 1.100.1 installed by the user on 2026-12-19; versions re-checked with `cargo info`; coding and design guides read in full. |
| 1 Skeleton + cockpit shell | In progress | | `ade-core` done (21 tests). `ade-ui` in progress. |
| 2 Agent dock terminal | Not started | | |
| 3 Claude Code bridge | Not started | | |
| 4 Git + worktree pool | Not started | | |
| 5 Profiles, agent kit, gates | Not started | | |
| 6 MCP + devices | Not started | | AXe and scrcpy are missing (Needs the user), so parts will be Partial. |
| 7 Polish + dogfooding | Not started | | |

Status values: `Not started`, `In progress`, `Done`, `Partial`.

## Current focus

Phase 1: `ade-ui` Mission Control shell on top of `ade-core`.

Working notes for whoever resumes:

- `cargo` is not on `PATH` inside agent shells; start every command with `. "$HOME/.cargo/env"`.
- First full build of GPUI Kit took 1m 15s and `target/` is about 2 GiB.
- Verified GPUI Kit facts are collected in `.ade/docs/api-notes.md`.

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

