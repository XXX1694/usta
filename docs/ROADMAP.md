# Usta — Roadmap

Revised 2026-12-19: the brain is the real interactive Claude Code CLI in an embedded terminal; Usta observes it through hooks, the status line, the transcript and git, and never types into it on its own. See `docs/VISION.md`. The ACP client is no longer on the roadmap.

Each phase is a vertical slice. A phase is Done only when every acceptance criterion holds and the green check passes (check, test, clippy `-D warnings`, fmt, `--smoke`). If a criterion depends on something only the user can provide (hardware, an installed SDK, a login, a purchase), mark the phase `Partial`, record the exact blocker and the command to unblock it in `docs/PROGRESS.md`, and move on.

## Phase 0 — Bootstrap

Done. See `docs/PROGRESS.md`.

## Phase 1 — Walking skeleton and cockpit shell

Crates: `ade-core`, `ade-ui`.

- `ade-core`: domain models (`TraceEvent` with a detail level, `Session`, `Project`, `AgentStatus`, `GateStatus`, `ActivityItem`), SQLite persistence with migrations, typed `EventBus`, unit tests. Existing work stays; extend it for sessions across projects and the three detail levels.
- `ade-ui`: GPUI Kit bootstrap, bundled Manrope + JetBrains Mono, dark high-contrast theme, the layout from `docs/VISION.md`: left rail with Home and projects, center switcher (Home cards, Activity, Diff placeholder, Editor placeholder), adaptive right viewport placeholder, and the agent dock area with its status strip (terminal placeholder until Phase 2).
- A scripted demo feed on a background task drives Home cards and the Activity feed in human language across two or three fake projects, with level-3 rows expandable on click.
- `--smoke` flag works.

Acceptance: the app launches, Home shows live cards for several fake sessions, Activity streams human-language rows that expand to raw detail, all regions render, smoke exits 0.

## Phase 2 — Agent dock terminal

Crate: `ade-terminal`.

- PTY spawn with the user's login shell environment, alacritty_terminal grid as the model, GPUI rendering with ANSI colors, cursor, scrollback, mouse selection, copy / paste, keyboard input including the keys Claude Code's TUI needs, resize.
- Dock with tabs (`claude`, `codex`, shell), new-tab presets that start `claude` or `codex` in the selected project or slot directory, collapse / resize / full-height toggle.
- **Add project** flow: pick a folder, detect the stack, persist the project in SQLite, show it in the left rail. Projects survive restarts; remove and re-order are supported.
- **New session** launcher on project cards and in the left rail: choose agent (`claude` or `codex`), location (main repo or a free slot once Phase 4 lands), and permission mode; opens a dock tab running the agent in that directory. A plain shell tab where the user types `claude` or `codex` by hand must work too.

Acceptance: an interactive `claude` session runs in the dock and is fully usable (typing, slash commands, permission prompts, scrolling); `vim` and `htop` work; resize reflows; no main-thread blocking; projects added through the Add project flow persist across restarts; New session opens a working agent tab in the right directory. Tests cover the model layer and project persistence.

## Phase 3 — Claude Code bridge

Crate: `ade-bridge`.

- Local HTTP endpoint (loopback only, per-install token) receiving Claude Code HTTP hook events; typed parsing of every event listed in `docs/VISION.md` A; unknown fields tolerated.
- Hook installer / remover for a project's `.claude/settings.local.json`, merging with existing content and never touching committed settings.
- Status line command that forwards Claude Code's status JSON (model, context, rate limits) to Usta and prints a normal status line.
- Read-only transcript tailing for assistant text.
- Mapping into `TraceEvent`s and `ActivityItem`s: task list progress, subagent roles, edits grouped by file / component, permission requests as `Needs you`, stop / failure / compaction states. Sessions are matched to dock tabs by `session_id` and working directory.
- Home cards, Activity feed and the status strip now run on real data; the demo feed stays available behind a flag.
- **Add project, bridge part:** adding a project installs Usta's hooks and status line into its `.claude/settings.local.json` and registers the Usta MCP server for it; removing a project cleans both up. A health indicator per project shows whether hooks are delivering events.
- **Session restore:** Usta records each dock tab's project, directory, agent and Claude Code `session_id` (from hook payloads). On startup Home lists yesterday's sessions with their last activity and offers **Resume**, which opens the tab and runs `claude --resume <session_id>` (Codex: its own resume command when available). Closing Usta warns when agents are still working.
- **Notifications:** a macOS notification when a session moves to `Needs you`, finishes, or fails a gate, clicking it focuses that session.
- Codex best-effort from its session logs; `Partial` is acceptable.
- Integration tests replay recorded hook payloads; no network or login needed.

Acceptance: starting `claude` in the dock and giving it a real task produces live human-language activity, task progress, a `Needs you` card on permission prompts, and accurate context / plan usage in the status strip; after quitting and relaunching Usta, Resume continues the same Claude Code conversation; a permission prompt raises a notification.

## Phase 4 — Git and worktree pool

Crate: `ade-git`.

- gix status and Git Pulse badges with file watching (notify).
- Diff & Review: unified and side-by-side, grouped by file, Stage / Commit / Revert Hunk, inline comments with "Send to agent" which pastes the comment, file and line into the focused session's terminal input without submitting.
- Worktree slot pool per `docs/VISION.md` C, with one dock session per slot, recycle, APFS CoW seeding, shared cache env, GC, disk usage, Merge Slot.

Acceptance: an agent edit appears in the diff live, a hunk can be reverted, a comment lands in the agent's input, slots recycle without losing caches. Tests run against temporary repositories.

## Phase 5 — Project profiles, agent kit and gates

Crate: `ade-project`.

- Stack detection driving right-viewport tabs, default gates and suggested agents; backend `Runtime` tab (log tail of a configured run command, recent HTTP requests if a proxy or log format allows, test results).
- Agent kit: UI to create and edit `.claude/agents/` and `.claude/skills/` per project from a personal library; importer that converts a folder of plain prompt files into skills with generated one-line descriptions the user can edit.
- `.ade/config.toml` gates executed by a Stop hook through the bridge: zero-token checks, raw failure output returned so the agent continues, retry cap, results in Activity and badges.

Acceptance: opening a Flutter, a web and a backend project shows the right tabs and gates for each; a failing gate makes the agent keep working without user input; imported prompts appear as skills Claude Code uses.

## Phase 6 — MCP server and devices

Crates: `ade-mcp`, `ade-devices`.

- `ade-mcp` built on rmcp, registered with Claude Code for the project (`.mcp.json` or `claude mcp add`), including `report_progress` and the device tools. Screenshot gatekeeper as a pure state machine with exhaustive unit tests.
- Web: `gpui-webview` preview, CDP accessibility snapshot, console and network failure streams.
- Android: headless emulator lifecycle, uiautomator dump → compact JSON, adb input tools, scrcpy stream into the viewport.
- iOS: simctl lifecycle, AXe accessibility tools, ScreenCaptureKit stream of the Simulator window.
- Throttled FPS, paused when hidden, graceful degradation with install hints.

Acceptance: Claude Code in the dock can drive a sample app on at least one platform available on this Mac using only accessibility tools, screenshot rules are enforced, the live stream shows in the viewport.

## Phase 7 — Polish and dogfooding

- Cmd+K command palette, settings UI, keyboard-first navigation.
- FPS / RAM profiling with numbers recorded in PROGRESS, fixes for hot spots.
- E2E tests for the critical flows.
- Self-hosting: one real Usta improvement built with Claude Code running inside Usta, documented in PROGRESS.
