# Usta — Roadmap

Each phase is a vertical slice. A phase is Done only when every acceptance criterion holds and the green check passes (check, test, clippy `-D warnings`, fmt, `--smoke`). If a criterion depends on something only the user can provide (hardware, an installed SDK, a login, a purchase), mark the phase `Partial`, record the exact blocker and the command to unblock it in `docs/PROGRESS.md`, and move on.

## Phase 0 — Bootstrap

- Environment audit written to `.ade/env-report.md`: `uname -a`, rustc, cargo, git, node, npx, `claude --version`, `npx -y @agentclientprotocol/claude-agent-acp --help`, `xcodebuild -version`, `xcrun simctl help`, `axe`, `adb version`, `emulator -list-avds`, `scrcpy --version`, Playwright / Chromium. Missing optional tools are recorded, not fatal.
- Rust ≥ 1.88 (required by `agent-client-protocol`); run `rustup update stable` if older.
- GPUI Kit agent skills installed into the project (`npx -y skills add longbridge/gpui-kit --skill gpui-kit --agent claude-code` and `--skill gpui-kit-design-guides`). Guides cached in `.ade/docs/` (`coding-guides.md`, `design-guides.md`, `getting-started.md` from gpui-kit.com). Coding and design guides read before any UI code.
- Current versions of every planned crate resolved and written to `docs/DEPENDENCIES.md`: gpui-kit (plus gpui-webview compatibility), agent-client-protocol, agent-client-protocol-tokio, agent-client-protocol-rmcp, rmcp, tokio, serde, serde_json, toml, tracing, tracing-subscriber, rusqlite (bundled), anyhow, thiserror, uuid, chrono, gix, similar, notify, alacritty_terminal, portable-pty (only if alacritty_terminal's own tty is insufficient), screencapturekit.

## Phase 1 — Walking skeleton and Mission Control shell

Crates: `ade-core`, `ade-ui`.

- `ade-core`: `TraceEvent` (stage, agent, kind, summary, payload, timestamps), `TaskSession`, `HandoffPacket`, `AgentStatus`, `GateStatus`; SQLite schema with migrations; typed `EventBus` over `tokio::sync::broadcast`; unit tests for serialization round-trips, persistence and bus fan-out.
- `ade-ui`: `gpui_kit` app bootstrap, bundled Manrope + JetBrains Mono, dark high-contrast theme, all 4 zones from `docs/VISION.md` with real layout and placeholder data where backends do not exist yet.
- A simulated event generator on a background task feeds the Live Execution Trace through the bus: rows stream in live, expand / collapse on click, filter by agent.
- `--smoke` flag works.

Acceptance: the app launches, the trace visibly streams, all zones render, smoke exits 0.

## Phase 2 — Embedded terminal

Crate: `ade-terminal`.

- PTY spawn of the user's login shell, alacritty_terminal grid as the model, rendering of the grid in a GPUI element with ANSI colors, cursor, scrollback, keyboard input, resize, copy.
- Terminal tab in the right viewport, multiple terminals supported.

Acceptance: `ls --color`, `htop` / `vim` usable, resize reflows, no main-thread blocking. Tests cover the model layer.

## Phase 3 — ACP agent integration

Crate: `ade-acp`.

- Spawn `@agentclientprotocol/claude-agent-acp` (uses the user's Claude Code login) through `agent-client-protocol` + `agent-client-protocol-tokio`.
- Read the agent's capabilities at `initialize` and build features on what it actually advertises. Do not assume `session/fork`, `session/rewind`, nested subagent transcripts or MCP-over-ACP; if absent, hide the control and record it in PROGRESS. MCP-over-ACP is behind the `unstable_mcp_over_acp` feature; `agent-client-protocol-polyfill` exists for agents without native support.
- Prompts from the Orchestrator bar, streaming of message chunks, tool calls and results into `TraceEvent`s, permission request UI (approve / deny / always), permission mode selector, context meter, cancel / takeover.
- A scripted mock ACP agent for integration tests so the suite runs without network or login.

Acceptance: a real prompt to Claude from the app streams live into the trace, a permission request can be approved in the UI, tests pass against the mock agent.

## Phase 4 — Git and worktree pool

Crate: `ade-git`.

- gix status and Git Pulse badges in the left rail with file watching (notify).
- Diff & Review view: unified and side-by-side, grouped by file, inline comments sent back to the active agent, Stage / Commit / Revert Hunk.
- Worktree slot pool per `docs/VISION.md` B: allocate, recycle, APFS CoW seeding, shared cache env, GC, disk usage per slot, Merge Slot.

Acceptance: an agent edit appears in the diff live, a hunk can be reverted, a comment reaches the agent, slots recycle without losing caches. Tests run against temporary repositories.

## Phase 5 — Orchestrator

Crate: `ade-orchestrator`.

- Planner → Implementer(s) → Deterministic Gate → Reviewer → QA as an explicit state machine with persisted `HandoffPacket`s.
- `.ade/config.toml` gates (commands, timeouts, working dir); failures loop raw output back to the Implementer without waking later stages; retry cap.
- Skills registry with `manifest.toml`, compact index for the Planner, full injection only into matching subagents, import from `.claude/skills/`, and an importer command that turns a folder of plain prompt files into skills.
- Pipeline stage strip in the UI, per-stage trace grouping.

Acceptance: a real task runs through all five stages on a sample Flutter or Rust project, a failing gate loops back without calling the Reviewer, the Planner only ever receives the index.

## Phase 6 — MCP server and devices

Crates: `ade-mcp`, `ade-devices`.

- `ade-mcp` built on rmcp + agent-client-protocol-rmcp, attached to sessions via MCP-over-ACP (or the polyfill). Screenshot gatekeeper as a pure state machine with exhaustive unit tests.
- Web: `gpui-webview` preview tab, CDP accessibility snapshot, console and network failure streams.
- Android: headless emulator lifecycle, uiautomator dump → compact JSON, adb input tools, scrcpy stream into the viewport.
- iOS: simctl lifecycle, AXe accessibility tools, ScreenCaptureKit stream of the Simulator window into the viewport.
- Throttled FPS, paused when hidden, graceful degradation with install hints when tools are missing.

Acceptance: QA stage can drive a sample app on at least one platform available on this Mac using only accessibility tools, screenshot rules are enforced, the live stream shows in the viewport.

## Phase 7 — Polish and dogfooding

- Cmd+K command palette, config UI for `.ade/config.toml` and skills, keyboard-first navigation.
- FPS / RAM profiling with numbers recorded in PROGRESS, fixes for hot spots.
- E2E test suite for the critical flows.
- Self-hosting: one real Usta improvement implemented through Usta itself, documented in PROGRESS.
