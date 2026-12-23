# Usta — Roadmap

Revised 2026-12-19: the brain is the real interactive Claude Code CLI in an embedded terminal; Usta observes it through hooks, the status line, the transcript and git, and never types into it on its own. See `docs/VISION.md`. The ACP client is no longer on the roadmap.

Each phase is a vertical slice. A phase is Done only when every acceptance criterion holds and the green check passes (check, test, clippy `-D warnings`, fmt, `--smoke`). If a criterion depends on something only the user can provide (hardware, an installed SDK, a login, a purchase), mark the phase `Partial`, record the exact blocker and the command to unblock it in `docs/PROGRESS.md`, and move on.

## Phase 0 — Bootstrap

Done. See `docs/PROGRESS.md`.

## Phase 1 — Walking skeleton and cockpit shell

Crates: `ade-core`, `ade-ui`.

- `ade-core`: domain models (`TraceEvent` with a detail level, `Session`, `Project`, `AgentStatus`, `GateStatus`, `ActivityItem`, timeline items for prompts, agent text, tool rows, tasks, permission and question cards), SQLite persistence with migrations, typed `EventBus`, unit tests. Existing work stays.
- `ade-ui`: GPUI Kit bootstrap, bundled Manrope + JetBrains Mono, one outline icon set, and the visual design and layout from `docs/VISION.md` (read the screenshots in `.ade/design-refs/` first): sidebar with Home, Pinned, Working and project groups; Home inbox; session view with the chat timeline and composer; right panel with `Changes`, `Preview` and `Terminal` tabs (placeholders where backends do not exist yet).
- The scripted demo feed drives Home cards and full session timelines across two or three fake projects: prompts, agent text, merged tool rows with icons that expand inline, a task checklist, a permission card and a question card.
- `--smoke` flag works.

Acceptance: the app launches, looks light and uncluttered next to the references, Home shows live cards for several fake sessions, a session timeline streams with icon rows that expand, all regions render, smoke exits 0.

## Phase 2 — Session terminals

Crate: `ade-terminal`.

- PTY spawn with the user's login shell environment, alacritty_terminal grid as the model, GPUI rendering with ANSI colors, cursor, scrollback, mouse selection, copy / paste, keyboard input including the keys Claude Code's TUI needs, resize.
- Each session owns a PTY running its agent; the PTY keeps running when the `Terminal` tab is hidden. Extra shell tabs per session, terminal presets, and a global shortcut to show or hide the terminal.
- **Add project** flow: pick a folder, detect the stack, persist the project in SQLite, show it in the sidebar. Projects survive restarts; remove and re-order are supported.
- **New session** launcher in the sidebar and on Home: choose agent (`claude` or `codex`), location (main repo or a free slot once Phase 4 lands), and permission mode; starts the agent's PTY in that directory and opens the session view. A plain terminal tab where the user types `claude` or `codex` by hand must work too.

Acceptance: an interactive `claude` session runs in a session PTY and is fully usable in the `Terminal` tab (typing, slash commands, permission prompts, scrolling); `vim` and `htop` work; resize reflows; no main-thread blocking; projects persist across restarts; New session opens a working agent in the right directory. Tests cover the model layer and project persistence.

## Phase 3 — Claude Code bridge and live chat view

Crate: `ade-bridge`.

- Local HTTP endpoint (loopback only, per-install token) receiving Claude Code HTTP hook events; typed parsing of every event listed in `docs/VISION.md`, including `MessageDisplay`; unknown fields tolerated.
- Hook installer / remover for a project's `.claude/settings.local.json`, merging with existing content and never touching committed settings; status line forwarder; read-only transcript tailing.
- **Live chat view on real data:** the session timeline is built from hooks and the transcript: prompts, streamed agent text, merged tool rows (reads, edits with +/− counts, commands with pass / fail summaries, searches, subagents), task checklist from TaskCreated / TaskCompleted, gate rows.
- **Composer → PTY:** text sent from the composer is written into the session's PTY as the user's input; slash commands typed in the composer pass through; the permission mode picker maps to Claude Code's mode switching.
- **Permission cards** answered through the `PermissionRequest` hook decision; **question cards** answered by sending the chosen option to the PTY, with `Open terminal` as a fallback whenever the state cannot be mirrored reliably.
- Home cards and status lines run on real data; the demo feed stays behind a flag.
- **Add project, bridge part:** adding a project installs hooks, status line and the Usta MCP server for it; removing a project cleans up. A health indicator shows whether hooks are delivering events.
- **Session restore:** Usta records each session's project, directory, agent and Claude Code `session_id`. On startup Home lists previous sessions and offers **Resume** (`claude --resume <session_id>`; Codex: its own resume when available). Quitting warns when agents are still working.
- **Notifications:** macOS notification on `Needs you`, finish and gate failure; clicking focuses the session.
- **Codex in chat mode** through `@agentclientprotocol/codex-acp` (ChatGPT login) via the `agent-client-protocol` crate, rendering the same timeline from ACP updates. `Partial` is acceptable if the adapter lacks something.
- Integration tests replay recorded hook payloads and ACP messages; no network or login needed.

Acceptance: starting a Claude session and typing a real task in the composer produces a live, clean timeline with icon rows and a task checklist; a permission prompt appears as a card and can be allowed from the UI; a question appears as a card; Resume continues the same conversation after relaunch; a Codex session works in chat mode or is marked `Partial` with the reason.

## Phase 4 — Git and worktree pool

Crate: `ade-git`.

- gix status and Git Pulse badges with file watching (notify).
- `Changes` panel: header with `+/−`, file count and status pill (`Ready to merge`), unified and side-by-side diffs grouped by file with a `Viewed` checkbox, Stage / Commit / Revert Hunk / Open PR, inline comments with "Send to agent" which puts the comment, file and line into the composer for the user to send.
- Worktree slot pool per `docs/VISION.md` C, with one dock session per slot, recycle, APFS CoW seeding, shared cache env, GC, disk usage, Merge Slot.

Acceptance: an agent edit appears in the diff live, a hunk can be reverted, a comment lands in the agent's input, slots recycle without losing caches. Tests run against temporary repositories.

## Phase 5 — Project profiles, agent kit and gates

Crate: `ade-project`.

- Stack detection driving `Preview` tabs, default gates and suggested agents; per-project setup script and a `Run` button that starts the dev command and opens Preview; backend `Runtime` tab (log tail of a configured run command, recent HTTP requests if a proxy or log format allows, test results).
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

## Later — the composer, from design pass 2

From `docs/research/agent-ide-review.md`; not part of any phase yet.

- An interface text-size setting next to the terminal's (Zed, Cursor).
- The goal card's verdict (Achieved, Couldn't be achieved) read from the transcript once its `goal_status` record is documented.
- A checkpoint before a goal starts, to go back to in one click (opcode).

## Next — after the first day (2026-12-24)

In this order. Each item says what a person gains, where it comes from and when it is done.

1. **Less noise, one motion.** The look and the movement of the owner's references, measured frame by frame: one curve for everything that opens or folds, a finished thing folds into one line, light runs through the one line that works, a question is amber in one place of a column and not in twelve, a team stands once and not twice. Done when a stranger names what waits for him in three seconds and the owner likes it beside his references.
2. **The team only where it pays.** On hard tasks Usta was as right as bare Claude Code but took 126 minutes instead of 72, and a fix of two lines cost 3.58 instead of 1.31 dollars (`docs/HARNESS.md`). The lead makes small fixes itself, workers come for large ones. Done when the hard tasks, two runs each, are not slower than bare Claude Code by more than a quarter and not dearer.
3. **An install without a warning.** A Developer ID certificate and notarization take away the Privacy & Security step, which every new person meets first. Needs the owner's Apple Developer account. After that Usta can bring its new version by itself instead of leading to the download.
4. **A second Mac.** Nobody has installed Usta on a clean Mac yet: Gatekeeper, folders macOS asks about, no developer tools, Intel. Eleven steps are written down. Done when the rows "not checked" of `docs/SCENARIOS.md` that name a second Mac are settled.
5. **Going back and the proof, on screen.** The harness keeps checkpoints and proofs of checks; the window shows neither. One button "Go back to before this" at a request, and one line that says what was really checked.
6. **What the everyday list still holds** (`Known issues` in `docs/PROGRESS.md`): Commit, Merge and End session in the command palette, a merged session that puts itself away, `.ade/config.toml` that does not stand among the agent's changes, a chat that keeps still while a row opens.
7. **Reading for everybody.** VoiceOver through a whole session, a text size of the interface, larger contrast. None of it was tried with a person who needs it.
8. **More than one Claude account and Codex in the chat.** Codex runs in the terminal only.
9. **Builds that do not wait.** GitHub had no free Mac for hours on 2026-12-23. The release can be built on a person's Mac with the same script; a runner of its own or a paid one would take the wait away.
