# Usta — Product Vision

## What it is

A native Rust desktop ADE where the user directs a pipeline of AI agents instead of typing code. The text editor is secondary. At a glance the user always sees:

1. Which pipeline stage and which subagent is running.
2. Exactly which tool call, file edit or command each subagent is executing right now.
3. The live git diff and the deterministic build / test gate status.
4. Live simulator or web preview output.

## Visual language

- Minimal, dark, high-contrast precision UI in the spirit of Zed, Linear and Raycast.
- Manrope for UI (fallback Inter, then system sans), JetBrains Mono for code, diffs and traces. Both fonts are bundled in the app (OFL).
- High information density with progressive disclosure: one-line rows that expand on click. No decorative avatars, no 3D, no gimmicks.

## Mission Control layout (4 zones)

1. **Left rail — Projects, worktree slots, Git Pulse.** Active projects, reusable worktree slots with live disk usage, active branches / tasks with compact badges (`+184 −42`, changed files, gate status, agent status: `Working`, `Needs Approval`, `Gate Failed`, `Ready for Review`).
2. **Center workspace (switchable / split).**
   - **Live Execution Trace** (primary): DevTools-style real-time stream of every subagent action as collapsible single-line rows, e.g. `[Implementer] Edit auth_bloc.dart (+12 −4)`, `[Gate] flutter test — 14 passed`, `[QA] AXe tap "Login"`. Expanding a row shows full tool input, output, reasoning and logs.
   - **Diff & Review**: unified / side-by-side diff of agent changes grouped by file or stage, inline line comments that go straight back to the active agent, `Stage`, `Commit`, `Revert Hunk`, `Merge Slot`.
   - **Minimal editor**: tree-sitter highlighted editor for quick manual edits.
3. **Right viewport — tabs `iOS Sim | Android | Web | Terminal`.** Non-blocking live streams of the booted iOS Simulator, headless Android emulator, embedded web preview, embedded PTY terminal, plus a compact QA Verification Card (test checklist and the single allowed final screenshot).
4. **Bottom Orchestrator bar.** Prompt input for the orchestrator, per-subagent context-window meters, permission mode selector (`Default`, `Accept Edits`, `Plan`, `Auto`), instant `Pause / Takeover`.

## Built-in agentic capabilities (engine features, not prompt hacks)

### A. Orchestration engine and skills registry

The user has about 20 specialist personas / knowledge bases (Flutter, iOS, Android, Backend, Design Review, QA, Security…). Loading all of them into every session degrades quality.

Pipeline:
1. **Planner** — splits the task into verifiable subtasks and picks only the relevant skills from the index.
2. **Implementer** — one or more parallel subagents editing code in isolated contexts.
3. **Deterministic Gate** — pure Rust, zero LLM tokens. Runs the checks configured in `.ade/config.toml` (cargo check, flutter analyze, linters, builds, unit tests). On failure the raw compiler / test output goes straight back to the Implementer without waking Reviewer or QA.
4. **Reviewer** — fresh context that receives only a `HandoffPacket` (task spec, git diff, gate results, selected review skill).
5. **Verifier / QA** — fresh context running UI / E2E verification on iOS, Android or web.

Skills registry (`.ade/skills/`, plus import from `.claude/skills/`): each skill is a folder with a small `manifest.toml` (name, one-sentence trigger, stages, tags) and a full `SKILL.md` with references. The orchestrator only sees the compact one-line index. Full skill content is injected only into the subagent whose task matches. A built-in importer turns the user's existing prompts into skills.

Clean handoffs: raw multi-turn history never crosses stages. Compact structured `HandoffPacket`s are persisted in SQLite and only the packet is injected into the next stage's ACP session.

Telemetry: every ACP tool call, tool result, nested subagent event, file diff, token / context estimate and stage transition is emitted as a typed `TraceEvent` on the `ade-core` bus and rendered live.

### B. Reusable worktree pool

- Fixed pool of warm slots per project (default `max_slots = 2`, configurable 1–4) under `~/.ade/worktrees/<project_hash>/slot-N`.
- Single-task mode works directly on the main repo or slot-1.
- A finished, merged slot is recycled (fetch, reset, switch branch) and keeps its warm build caches.
- Shared cache env vars (`PUB_CACHE`, `GRADLE_USER_HOME`, shared DerivedData, `CARGO_TARGET_DIR` where safe); new slots are seeded with APFS copy-on-write (`cp -c -R`).
- Background GC of stale worktrees; disk usage per slot shown in the left rail.

### C. Non-blocking devices and a hard screenshot gatekeeper

Agents never take over the user's mouse or keyboard and never screenshot every step.

- Accessibility tree first, exposed as tools by `ade-mcp` and attached via MCP-over-ACP:
  - iOS Simulator: `xcrun simctl` plus accessibility tree inspection and interaction through the AXe CLI.
  - Android: headless `emulator -avd <name> -no-window`, `adb shell uiautomator dump` parsed into compact JSON, interaction through `adb input`.
  - Web: embedded `gpui-webview` plus CDP accessibility snapshot, console error stream, network failure log.
- `device_screenshot` is a Rust state machine with a hard budget per verification run:
  - During navigation / interaction: rejected with a deterministic message telling the agent to use `get_accessibility_tree`.
  - Allowed only (1) right after an assertion failure or crash (`failure_capture`), or (2) once after all checks pass (`final_design_review`, max 1 per run), shown in the QA Verification Card.
- Live viewport: iOS Simulator via ScreenCaptureKit, Android via scrcpy, throttled to 15–30 FPS while visible and paused when the tab is hidden.

## Target user and machine

One power user on an Apple Silicon Mac with an existing Claude Code subscription, Flutter / iOS / Android tooling. Optional tools (AXe, scrcpy, emulators) may be missing: the app degrades gracefully and shows one-click install hints.
