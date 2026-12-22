# Usta

Usta is a native, GPU-accelerated Agentic Development Environment (ADE) written in Rust on GPUI Kit. The brain is the user's real interactive Claude Code CLI running in an embedded terminal dock; Usta surrounds it with a cross-project overview, a human-language activity feed, git review, live device / web / backend previews and deterministic gates. Usta observes the agent through Claude Code hooks, the status line, the transcript and git, and never types into an agent session on its own.

- Product vision: `docs/VISION.md`
- Phases and acceptance criteria: `docs/ROADMAP.md`
- Live state, decisions, blockers: `docs/PROGRESS.md` — read it at the start of every session and after every context compaction, update it after every milestone
- Design system (roles, components, tokens; `--gallery` shows them): `docs/DESIGN.md`
- Verified dependency versions: `docs/DEPENDENCIES.md`
- Cached GPUI Kit guides: `.ade/docs/`

## Commands

```
cargo check --workspace --all-targets
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
cargo run -p ade-ui
cargo run -p ade-ui -- --smoke
./scripts/bundle-macos.sh
```

`bundle-macos.sh` builds `target/bundle/Usta.app` and `Usta-<version>.dmg`. The bundle is a release build and opens a real window: an agent never launches it.

`--smoke` opens the main window, renders the first frame, prints `SMOKE_OK` and exits with code 0. It is the only way an agent verifies the GUI launches. Run it under `timeout 60`.

## Workspace

| Crate | Responsibility |
| - | - |
| `ade-core` | Domain models, `TraceEvent`, `TaskSession`, `HandoffPacket`, SQLite persistence (rusqlite), typed tokio broadcast `EventBus` |
| `ade-ui` | GPUI Kit desktop app, Mission Control layout, views only |
| `ade-terminal` | Embedded PTY, terminal grid model, agent dock sessions |
| `ade-bridge` | Claude Code bridge: local hook endpoint, hook installer, status line forwarder, transcript tailing, activity mapping |
| `ade-git` | gix status, similar diffs, worktree slot pool and GC |
| `ade-project` | Stack detection, project profiles, agent kit (`.claude/agents`, `.claude/skills`), gates via Stop hook |
| `ade-board` | Scenarios as TOML, the runner without a model, variants, the limit, reports and films; knows devices, not agents |
| `ade-mcp` | Built-in MCP server, screenshot gatekeeper |
| `ade-devices` | iOS Simulator, Android emulator, web preview |

Create a crate in the phase that first needs it. Never add empty placeholder crates. Dependencies flow toward `ade-core`; `ade-ui` is the only crate that depends on `gpui-kit`.

## Non-negotiables

- The UI must stay light, calm and minimal as described in `docs/VISION.md` → Visual design. Look at `.ade/design-refs/` before UI work. One outline icon set, one accent color, hairline borders, no clutter; when in doubt, remove.
- Never write comments in code: no `//`, no `///`, no `//!`, no block comments. Code explains itself through names, types and small functions.
- Never add AI attribution to commits or PRs: no `Co-Authored-By`, no "Generated with".
- Depend on the `gpui-kit` facade only, never on `gpui-component` or `gpui` directly. Call `gpui_kit::init(cx)` first.
- Never guess GPUI Kit APIs from React, CSS, or older GPUI / gpui-component versions. Verify every type and method in the installed crate source under `~/.cargo/registry/src` or at `https://gpui-kit.com/component/<name>.md` before using it. Use the `gpui-researcher` subagent for lookups.
- Nothing blocking on the GPUI main thread: no file or network I/O, no process spawns, no git calls, no SQLite. Tokio runs on background threads; results reach GPUI entities through channels and `cx.spawn` / the background executor.
- `ElementId`s derive from stable domain ids, never from list indices alone or random values.
- Spell out `Context<T>` / `App` / `Window` parameters; do not alias them.
- `thiserror` in libraries, `anyhow` in binaries. No `unwrap` / `expect` outside tests and startup wiring.
- Keep files under 400 lines and modules single-purpose.
- macOS-specific code sits behind `#[cfg(target_os = "macos")]`; the workspace must compile on the dev Mac (Apple Silicon).
- Check versions with `cargo search` / `cargo info` before adding a dependency, pin them in `[workspace.dependencies]`, record them in `docs/DEPENDENCIES.md`.
- Every phase ends green: check, test, clippy with `-D warnings`, fmt, smoke.

## Subagents (`.claude/agents/`)

- `gpui-researcher` — read-only lookups of GPUI Kit / crate APIs with exact signatures. Run several in parallel.
- `rust-gatekeeper` — runs the full green check and returns a compact error digest. Never edits.
- `phase-reviewer` — fresh-context review of a finished phase against its acceptance criteria in `docs/ROADMAP.md`. Never edits.

## Git

Conventional Commits, one commit per coherent milestone, push to `origin main` at the end of each phase. Never force-push, never rewrite pushed history.
