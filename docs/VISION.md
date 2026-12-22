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

The look is dark, clean and alive: Paradev is the primary reference, with specific details taken from Antigravity, Warp, Grok Build and Conductor, and spacing, type and highlight techniques borrowed from Linear, Raycast and Vercel. Reference screenshots live in `.ade/design-refs/` (local only, not committed); read them before UI work. Since the design pass of 2026-12-20 the old "restraint first, no glow" rule is replaced: still no clutter, but code is coloured, the working agent breathes and the things that wait for you glow softly.

- **Calm, then expressive where it matters.** A dark ladder of surfaces: code and chrome lowest, then the canvas, cards, menus; hairline borders, no gradients, no heavy shadows. One accent color, turquoise `#2fd3c1` (chosen by the owner on 2026-12-20 over copper, lime and the old blue `#5b9cf5`: no other developer tool leads with it, it is the colour of Central Asian masters' tilework, and it stays clear of the amber of Needs you; success moved to a greener `#6fcf73` to keep its distance), for focus, progress, the primary action and the agent at work. Amber is the one colour of what waits for you. Status colors (working, needs you, done, failed) appear as small dots, short labels and the agent mark.
- **Tokens, not values.** Every spacing, radius, size and type value in a view comes from `crates/ade-ui/src/tokens.rs`; colours come from `theme.rs`. Which token and which component a screen uses is written down in `docs/DESIGN.md`, and `cargo run -p ade-ui -- --gallery` shows them all in one window. A view never writes a raw pixel or hex value.
- **Spacing.** One scale on a 4 px grid: 2, 4, 8, 12, 16, 20, 24, 32, 40, 48 (`space::S0_5` … `space::S12`). Tight inside a group (4–8), air between groups (12–24), page margins 24–32. Rows: 24 (checklist, compact), 28 (sidebar, timeline, menus), 32 (options, palette), 36 (quiet project rows), bars 44.
- **Radii.** 6 for rows, buttons and inputs; 8 for cards, code blocks and panels; 12 for the composer and dialogs. An inner radius is the outer one minus the gap.
- **Typography.** Manrope for UI, JetBrains Mono for code, paths, commands and diffs (both bundled, OFL). Scale with line heights: caption 12/16, meta 13/18, body 14/22, prose 15/24 (what the person and the agent say), title 16/24, heading 22/28, code 13/20. Hierarchy through size and weight (≤ 600), never through colour noise. Sentence case everywhere.
- **Icons.** GPUI Kit's bundled Lucide set only, outline, 16 px in rows and 14 px inline, muted by default, full contrast on hover or selection. Each timeline action has its own glyph (read `Eye`, edit `FilePen`, command `SquareTerminal`, search `TextSearch`, git `GitBranch`, subagent `Bot`, check `ShieldCheck`, device `Smartphone`, other tool `Wrench`). The agent is Usta's own mark, not a vendor logo: embers, seven dots in a honeycomb (chosen by the owner on 2026-12-20 from a prototype with a spark and a shanyrak). A Shell session keeps the terminal glyph. No emoji, no filled or multicolour action icons. The one exception is the mark of a project's stack: the brand's own colour logo, so Flutter, Swift or Go read at a glance (`docs/DESIGN.md` → Icons).
- **Code.** Code in agent text, tool details and diffs is highlighted with Usta's own calm palette on the code surface `#18181b`: keyword `#b4a1f0`, string `#9fd19a`, number and constant `#e5b87c`, function `#7fb2f2`, type `#e8d58e`, property and attribute `#e6a3be`, tag `#ec9a8a`, comment `#9a9aa4`, operator `#a1a1aa`, text `#d4d4d8`. Every colour keeps at least 4.5:1 against the code surface. Added and removed lines get a 10 % tint of success or danger and a 2 px stripe on the left.
- **Glow.** One glow in a window: the amber ring and halo of the card that waits for your answer. The focused composer has a turquoise ring without a blur; a working agent's mark above the composer has a small halo. Nothing else glows.
- **Motion.** Fast 120 ms for hover colour, base 180 ms for new rows and cards (fade plus a 6 px slide, ease-out cubic) and for expanding or collapsing rows and groups by height; the tab indicator keeps the kit's own 280 ms move and text fade. While the agent works its embers flicker, each dot at its own phase and pace, under a soft accent halo; above the composer the thinking line shows the embers, a craft verb that turns every 3.2 s (Forging, Tempering, Chiseling, Measuring twice…) with a light sweeping across it, the seconds of the turn and the agent's current activity. Every repeating animation steps on one shared 40 ms clock (25 frames a second), so the embers, the shimmer and the background wake the window together, never one after another. New rows slide in only when they arrive one by one; a burst (history, a replay, a fast stream) appears at once. Nothing bounces.
- **Living background.** Behind Home and the session, in the margins outside the reading column (faded out over 60 px towards it), barely visible lines of code-like tokens sit at 6 % opacity. While any agent works each glyph pulses on its own period around 4 s; near the mouse (150 px) the glyphs brighten towards the accent and scramble, and the light fades 0.6 s after the mouse stops. A resting window with no working agent paints it once and asks for no frames. With Reduce motion (Settings, default from macOS) only state changes remain. When nothing moves, the window asks for no frames.
- **Progressive disclosure.** Every list row is one line by default; details expand inline on click. Empty states are a single quiet sentence with one action.
- **Grouping.** Sidebar: Pinned, Active (working, waiting for you, failed checks, in a stable order), then projects, each with a collapsible header and its earlier sessions. Home: Needs you, Working, Ready for review, Idle, then quiet projects; All / Waiting keeps the two sections that wait for you. The work of a subagent is one block in the feed. Timeline: a turn is your message plus everything the agent did in reply, as one block; consecutive actions of the same kind merge into one row.

## Layout

1. **Sidebar (left).** `Home`, search and `New session` at the top; then `Pinned`, `Active` (sessions that work, wait for you or failed their checks), and one group per project listing its sessions and, folded, the earlier ones. Each row: icon, title, muted right-aligned meta (`+128 −41`, time); a small dot marks `Needs you`. Groups collapse.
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
