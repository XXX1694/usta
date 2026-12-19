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

## Visual design

The look is light, calm and minimal: Paradev is the primary reference, with specific details taken from Antigravity, Warp, Grok Build and Conductor. Reference screenshots live in `.ade/design-refs/` (local only, not committed); read them before UI work.

- **Restraint first.** One dark neutral background, one surface step for panels, hairline borders, generous spacing, no heavy boxes, no gradients, no glow, no shadows except for floating menus. One accent color, used only for focus, selection and the primary action. Status colors (working, needs you, done, failed) appear only as small dots and short labels.
- **Typography.** Manrope for UI at 13 px base with clear hierarchy through size and weight, not color noise; JetBrains Mono for code, paths, commands and diffs. Bundled (OFL).
- **Icons.** One modern outline icon set, used everywhere, consistent 1.5 px stroke, 16 px in rows and 14 px inline, muted by default, full contrast on hover or when active. Prefer GPUI Kit's bundled icon set; if it lacks a needed glyph, add Lucide icons (ISC licence) as SVG assets. No emoji, no filled or multicolor icons.
- **Progressive disclosure.** Every list row is one line by default; details expand inline on click. Empty states are a single quiet sentence with one action.
- **Motion.** Short (120–180 ms) fades and height transitions only; a subtle pulse on the status dot of a working agent. Nothing bounces.
- **Density without clutter.** Information is grouped and aligned on a strict grid; metadata (time, +/− counts, model) is right-aligned and muted.

## Layout

1. **Sidebar (left).** `Home`, search and `New session` at the top; then `Pinned`, `Working` (sessions with a pulsing status dot), and one group per project listing its sessions. Each row: icon, title, muted right-aligned meta (`+128 −41`, time); a small dot marks `Needs you`. Groups collapse.
2. **Home (center, when selected).** Antigravity-style inbox across all projects: one card per session with the task title, project, one-line current activity, task progress (`2 / 4`), status (`Running`, `Needs you`, `Idle`, `Ready for review`) and a `Review` button when ready. A toggle filters to pending items only. Quiet projects are listed below in a compact form with branch, uncommitted changes and how the last session ended.
3. **Session view (center, when a session is selected).** A chat-style timeline rendered from structured data, Paradev style:
   - The user's prompts as right-aligned bubbles.
   - The agent's text as plain left-aligned paragraphs.
   - Tool activity as compact one-line rows with a leading outline icon: eye for reads (`Read 3 files`), pencil for edits (`Edited SettingsDialog.tsx +86`), terminal for commands (`Ran flutter test · 14 passed · 1 failed`), search for searches, branch for git, bot for subagents (`Reviewer started`). Consecutive similar actions merge into one row. Clicking a row expands its inputs and outputs inline.
   - A Warp-style task checklist (`Tasks 4 / 9`) pinned at the top of the timeline, collapsible.
   - Grok Build-style question cards when the agent asks the user to choose (numbered options, `Skip`, `Continue`).
   - Permission requests as inline cards with `Allow`, `Allow always`, `Deny`.
   - Gate results as rows (`Gate · analyze passed · 14 tests passed`).
   - The composer at the bottom: input, agent and model label, permission mode picker (`Default`, `Accept edits`, `Plan`, `Auto`), attach, and a send button. A thin line above it shows context and plan usage.
4. **Right panel (session view), tabs:** `Changes` (Paradev / Conductor style: header with `+128 −41`, file count and a status pill such as `Ready to merge`; per-file diffs with a `Viewed` checkbox; inline comments; `Commit`, `Open PR`, `Merge slot`), `Preview` (adaptive to the project: iOS Sim, Android, Web, or Runtime for backends, plus the QA Verification Card), and `Terminal` (the raw Claude Code TUI of this session and extra shells). The panel can be collapsed.
5. **Terminal is always one shortcut away** but never the default view.

## How the chat view works

The chat is a view, not a different agent. Two backends feed the same timeline:

- **Claude Code (default): interactive CLI in a PTY.** Each session runs the real `claude` CLI in a PTY that lives in the session's `Terminal` tab. The timeline is rendered from hook events (tool calls, tasks, subagents, permission requests, stops), the `MessageDisplay` hook and the transcript file (agent text). Text typed in the composer is written into that PTY as the user's own input, exactly as if typed in the terminal. Permission cards answer through the `PermissionRequest` hook decision. Question cards answer by sending the chosen option to the PTY; if a state cannot be mirrored reliably, the card offers `Open terminal`. This keeps the session an ordinary interactive Claude Code session on the user's plan.
- **ACP (optional per session):** Codex through `@agentclientprotocol/codex-acp` with the ChatGPT login renders natively from ACP updates. Claude through `claude-agent-acp` is available only as an explicit opt-in, with a note that it draws from the plan's separate Agent SDK credit.

## Borrowed ideas checklist

- Paradev: overall visual language, chat timeline with icon rows, sidebar groups (`Pinned`, `Working`, per project), `Viewed` checkboxes and `Commit` / `Open PR` in Changes, workspace setup scripts, terminal presets, sessions that survive restarts.
- Antigravity: Home as an inbox with `Running` / `Idle` and `Review`; commenting on the agent's plan before it builds.
- Warp: the task checklist popover with progress.
- Grok Build: `In progress` / `Ready for review` grouping; question cards with numbered options.
- Conductor: `Ready to merge` header with checks; per-session `Run` button that starts the project's dev command and opens Preview.

## Daily flow

1. **First run per project:** Add project → pick a folder → Usta detects the stack, installs its hooks and status line into `.claude/settings.local.json`, registers its MCP server. The project stays in the left rail.
2. **Morning:** Usta opens on Home with three blocks: *Needs you* (permission requests, work ready for review, failed gates), *Working* (live session cards), *Projects* (quiet projects with branch, uncommitted changes and how the last session ended). Yesterday's sessions can be resumed with one click.
3. **Start:** New session on a project card or in the sidebar → pick `claude` or `codex`, main repo or a free slot → the session view opens with the agent running in that folder. Typing `claude` in a plain terminal tab works too; Usta matches the session to the project by directory.
4. **Work:** the user types the task in the composer. The timeline shows reads, edits, commands and tasks as clean rows; Home shows progress in plain words; Preview shows the app. Several sessions in several projects run in parallel.
5. **Decisions:** a permission request or question moves the card to *Needs you* and raises a notification; clicking it opens the session with the permission or question card ready to answer.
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
