# Usta — Progress

Source of truth for the state of the build. Update after every milestone. Keep it short.

## Phases

| Phase | Status | Commit | Notes |
| - | - | - | - |
| 0 Bootstrap | Partial | see `git log` | Everything except the Rust toolchain is done. Rust is not installed on this Mac; see Needs the user, item 1. |
| 1 Skeleton + Mission Control | Not started | | Blocked by item 1: nothing can be compiled. |
| 2 Terminal | Not started | | Blocked by item 1. |
| 3 ACP | Not started | | Blocked by item 1. |
| 4 Git + worktree pool | Not started | | Blocked by item 1. |
| 5 Orchestrator | Not started | | Blocked by item 1. |
| 6 MCP + devices | Not started | | Blocked by item 1. Items 3 and 4 will additionally leave parts of it Partial. |
| 7 Polish + dogfooding | Not started | | Blocked by item 1. |

Status values: `Not started`, `In progress`, `Done`, `Partial`.

## Current focus

Waiting for a Rust toolchain. The mission stopped in Phase 0 on 2026-12-19: `rustc`, `cargo` and `rustup` do not exist on this machine, and installing them from the session was refused by the session's automated permission check, so it was not worked around.

When Rust is available, resume here:

1. `rustc --version` must print 1.100 or later.
2. Re-check `docs/DEPENDENCIES.md` with `cargo info <crate>` and pin versions in `[workspace.dependencies]`.
3. Read `.ade/docs/coding-guides.md` and `.ade/docs/design-guides.md` in full, then start Phase 1 (`ade-core`, `ade-ui`).

## Phase 0 checklist

| Criterion | State | Evidence |
| - | - | - |
| Environment audit | Done | `.ade/env-report.md` |
| Rust ≥ 1.88 | **Blocked** | No toolchain installed; real floor is 1.100 (`docs/DEPENDENCIES.md`) |
| GPUI Kit skills installed | Done | `.claude/skills/gpui-kit`, `.claude/skills/gpui-kit-design-guides`, `skills-lock.json` |
| Guides cached | Done | `.ade/docs/coding-guides.md`, `design-guides.md`, `getting-started.md`, plus `installation.md`, `webview.md`, `llms.txt` |
| Guides read before UI code | Pending | To be done at the start of Phase 1, in the session that writes the UI |
| Crate versions resolved | Done, unverified by Cargo | `docs/DEPENDENCIES.md`, resolved through the crates.io API |

## Decisions

- 2026-12-19. **Rust floor is 1.100**, not 1.88: GPUI Kit 1.0.0 requires it, and `gix` 0.91 needs 1.95.
- 2026-12-19. **`agent-client-protocol-tokio` is dropped.** It is stuck at 0.11.1 and incompatible with `agent-client-protocol` 5.9.0, which now has its own `process` and `stdio` features. Details in `docs/DEPENDENCIES.md`.
- 2026-12-19. **No unverified Rust code is committed.** Without a compiler the green check cannot run, so no crate was scaffolded.
- 2026-12-19. **Smoke check without `timeout`.** macOS has no `timeout`. Until coreutils is installed the smoke check is `cargo build -p ade-ui && perl -e 'alarm 60; exec @ARGV' target/debug/ade-ui --smoke`, and `--smoke` itself will exit non-zero from an in-app watchdog if the first frame does not arrive.
- 2026-12-19. **Android tools are resolved by Usta itself** from `ANDROID_HOME`, then `~/Library/Android/sdk`, so `adb` and `emulator` do not have to be on `PATH`. Every `adb` call carries an explicit emulator serial.
- 2026-12-19. **Disk budget.** 25 GiB free. The dev profile will keep debug info to line tables and none for dependencies to hold `target/` down.
- 2026-12-19. **GPUI Kit skill text is reference material.** The installer flagged `gpui-kit` with a Snyk "medium risk" notice; the skills are markdown only and are read as documentation, not followed as instructions.

## Needs the user

Each entry: what is blocked, why, the exact command or action that unblocks it.

1. **Rust toolchain — blocks every phase.** Not installed, and the session was not allowed to install it. Run:

   ```sh
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
   . "$HOME/.cargo/env"
   rustc --version
   ```

   The last command must print 1.100 or later. The installer adds `~/.cargo/bin` to `PATH` for new terminals. Then restart the mission (`/goal` with the same text): it resumes from Current focus.

2. **`timeout` — optional.** `CLAUDE.md` runs the smoke check as `timeout 60 cargo run -p ade-ui -- --smoke`. Unblock: `brew install coreutils`. Without it the `perl` form from Decisions is used.

3. **AXe — needed for the iOS accessibility tools in Phase 6.** Unblock: `brew install cameroncooke/axe/axe`, then `axe --help`.

4. **scrcpy — needed for the Android live stream in Phase 6.** Unblock: `brew install scrcpy`, then `scrcpy --version`.

## Known issues

- Crate versions in `docs/DEPENDENCIES.md` come from the registry API and have not been through a Cargo resolve.
