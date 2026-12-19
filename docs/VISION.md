# Usta — Product Vision

## What it is

A native Rust desktop cockpit for AI-driven development across many projects at once. The brain is the real, interactive Claude Code CLI (and optionally Codex) running in a terminal docked inside Usta. Usta does not replace or drive the agent. It surrounds it with what a terminal cannot show: a cross-project overview, a human-language activity feed, git review, live device and web previews, project-aware tools and deterministic quality gates.

At a glance the user always sees:

1. Which projects have agents working, finished, or waiting for a decision.
2. What each agent is working on, in plain words: "Working on AuthBloc", "Finished LoginScreen", "Reviewing", "Walking through the Login screen on iOS". Raw commands are hidden unless asked for.
3. The live git diff and the gate status.
4. The live simulator, web preview or backend runtime for that project.

## Principles

- **Claude Code is the brain.** It runs as the user's own interactive session in an embedded terminal, signed in with the user's subscription. Its subagents, skills, `/goal`, auto mode and rewind are used as they are.
- **Usta observes and equips, it never puppeteers.** Usta never types prompts into an agent session on its own. Text reaches the agent only through an explicit user action (typing in the terminal, or clicking a button such as "Send comment to agent", which pastes the text into that session's input for the user to submit).
- **Structured data, not screen scraping.** Usta learns what the agent does from Claude Code hooks (HTTP hooks to a local Usta endpoint), the status line JSON, the session transcript file and git, never by parsing terminal output.
- **Meaning over mechanics.** Three detail levels: task, human-language activity, raw tool calls. The middle one is the default.

## Visual language

- Minimal, dark, high-contrast precision UI in the spirit of Zed, Linear and Raycast.
- Manrope for UI (fallback Inter, then system sans), JetBrains Mono for code, diffs, terminal and traces. Both fonts are bundled (OFL).
- High information density with progressive disclosure. No decorative avatars, no 3D.

## Layout

1. **Left rail.** `Home` at the top, then projects. Each project lists its active sessions and worktree slots with compact badges: `+184 −42`, changed files, gate status, agent status (`Working`, `Needs you`, `Gate failed`, `Ready for review`, `Idle`), slot disk usage.
2. **Center (switchable).**
   - **Home** (default when several projects are active): one card per active session across all projects — project, one-sentence current activity, progress of its task list, status, and a prominent "Needs you" state when a permission or decision is pending. Clicking a card opens that session.
   - **Activity**: the human-language feed for the selected session. Rows such as `Planner · split the task into 3 parts`, `Implementer · working on auth (3 files)`, `Implementer · finished LoginScreen`, `Gate · tests passed (14)`, `Reviewer · reviewing the diff`, `QA · walking through Login on iOS`. Expanding a row reveals the underlying tool calls, inputs and outputs (level 3).
   - **Diff & Review**: unified / side-by-side diff grouped by file, inline comments that can be sent to the agent's terminal input with one click, `Stage`, `Commit`, `Revert Hunk`, `Merge Slot`.
   - **Editor**: minimal tree-sitter editor for quick manual edits.
3. **Right viewport, adaptive to the project profile.** Tabs appear only when they make sense: `iOS Sim` and `Android` for Flutter / native mobile, `Web` for projects with a dev server, `Runtime` for backends (server logs, recent HTTP requests, test results, database peek). Full-stack projects show both sets. Includes the QA Verification Card.
4. **Agent dock (bottom of the center column).** Tabbed embedded terminals: `claude` sessions, `codex` sessions, plain shells. Resizable, collapsible, and expandable to full height with one shortcut. A thin status strip above it shows, for the focused session: model, permission mode, context-window usage, plan usage, and the session's current activity line.

## Daily flow

1. **First run per project:** Add project → pick a folder → Usta detects the stack, installs its hooks and status line into `.claude/settings.local.json`, registers its MCP server. The project stays in the left rail.
2. **Morning:** Usta opens on Home with three blocks: *Needs you* (permission requests, work ready for review, failed gates), *Working* (live session cards), *Projects* (quiet projects with branch, uncommitted changes and how the last session ended). Yesterday's sessions can be resumed with one click.
3. **Start:** New session on a project card → pick `claude` or `codex`, main repo or a free slot → a dock tab opens with the agent running in that folder. Typing `claude` in a plain shell tab works too; Usta matches the session to the project by directory.
4. **Work:** the user gives the task in the terminal. Home cards and the Activity feed show progress in plain words; the right viewport shows the app. Several sessions in several projects run in parallel; the dock can stay collapsed.
5. **Decisions:** a permission request moves the card to *Needs you* and raises a notification; clicking it focuses the terminal tab where the user answers.
6. **Done:** when the agent stops, gates run automatically; failures go back to the agent, success moves the card to *Ready for review*.
7. **Review:** Diff view, inline comments sent to the agent's input with one click, Commit, Merge Slot.
8. **Evening:** quitting Usta keeps the session list so everything can be resumed the next day.

## Built-in capabilities

### A. Claude Code bridge

- A local HTTP endpoint in Usta receives Claude Code hook events. Usta writes the hook configuration into each project's `.claude/settings.local.json` (never committed) with a per-install token, and removes it cleanly on request.
- Events used: SessionStart / SessionEnd, UserPromptSubmit, PreToolUse / PostToolUse / PostToolUseFailure, PermissionRequest, Notification, SubagentStart / SubagentStop, TaskCreated / TaskCompleted, Stop / StopFailure, PreCompact / PostCompact, CwdChanged.
- A Usta status line command receives Claude Code's status JSON (model, context, rate limits) and forwards it to the status strip while still printing a normal status line in the terminal.
- The transcript file (`transcript_path`) is tailed read-only for assistant text used in activity summaries.
- Human-language activity is derived without extra LLM calls: the agent's own task list (TaskCreated / TaskCompleted), subagent start/stop with the subagent type as the role, edits grouped by file and component, gate results, and an optional `report_progress` MCP tool the agent calls with one line.
- Codex sessions are supported best-effort from their session logs; fewer details are acceptable.

### B. Project profiles and agent kit

- Stack detection per project (pubspec.yaml, Xcode project, Gradle, package.json, Cargo.toml, go.mod, …) decides the right-viewport tabs, default gates and suggested agents.
- Agent kit management: Usta manages each project's `.claude/agents/` (Planner, Implementer, Reviewer, QA, specialists) and `.claude/skills/`. A library holds the user's ~20 specialist prompts; an importer turns plain prompt files into skills with a one-line description, so Claude Code loads full skill content only when a task matches.
- Deterministic gates from `.ade/config.toml` (cargo check, flutter analyze, linters, builds, unit tests) run as a Stop hook: when the agent declares it is done, Usta runs the checks with zero LLM tokens; on failure the hook returns the raw errors so the agent keeps working. Results show in the Activity feed and the left rail.

### C. Reusable worktree pool

- Fixed pool of warm slots per project (default `max_slots = 2`, configurable 1–4) under `~/.ade/worktrees/<project_hash>/slot-N`; each slot can host its own agent session in the dock.
- Single-task mode works directly on the main repo.
- Finished, merged slots are recycled (fetch, reset, switch branch) and keep their warm build caches. Shared cache env vars (`PUB_CACHE`, `GRADLE_USER_HOME`, shared DerivedData, `CARGO_TARGET_DIR` where safe); new slots are seeded with APFS copy-on-write (`cp -c -R`).
- Background GC of stale worktrees; disk usage per slot in the left rail.

### D. Devices, previews and the screenshot gatekeeper

Agents never take over the user's mouse or keyboard and never screenshot every step. Usta's built-in MCP server is registered with Claude Code (project `.mcp.json` or `claude mcp add`) and exposes:

- iOS Simulator: `xcrun simctl` plus accessibility tree inspection and interaction through the AXe CLI.
- Android: headless `emulator -avd <name> -no-window`, `adb shell uiautomator dump` parsed into compact JSON, `adb input` interaction.
- Web: embedded `gpui-webview` preview plus CDP accessibility snapshot, console errors and network failures.
- `device_screenshot` is a Rust state machine with a hard budget per verification run: rejected during navigation (with a message pointing to `get_accessibility_tree`), allowed only right after a failure or crash (`failure_capture`) and once after all checks pass (`final_design_review`), shown in the QA Verification Card.
- Live viewport streams (ScreenCaptureKit for the iOS Simulator, scrcpy for Android) throttled to 15–30 FPS while visible and paused when hidden.

## Subscriptions

- Claude: the embedded `claude` CLI is the user's own interactive Claude Code session on their plan. Usta never extracts or reuses its credentials.
- ChatGPT: the embedded `codex` CLI signed in with ChatGPT.
- Usta is a personal tool. If it is ever distributed, agent access must move to the user's own CLI sessions or API keys; Usta must never offer a Claude.ai login or proxy plan credentials.

## Target user and machine

One power user on an Apple Silicon Mac running several projects (backend-only, frontend-only, mobile, full-stack) with Claude Code and optionally Codex installed. Optional tools (AXe, scrcpy, emulators) may be missing: the app degrades gracefully and shows one-click install hints.
