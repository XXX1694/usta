# Changelog

## Unreleased

### Added

- The app icon, dark and light, as SVG, PNG and `.icns` (`assets/icon`), and a link preview image for the repository (`assets/social`).
- The license: MIT or Apache-2.0, at your option.
- The design system: `docs/DESIGN.md` (colour roles, type, spacing, radius, depth, motion, icons, components and words) and `ade-ui --gallery`, a window that shows every token and component and touches no data.
- A project shows the colour logo of its stack (Flutter, Swift, Next.js, Go and 26 more) in the sidebar, on Home and in the project header, and its silhouette in the command palette.
- A new Claude Code session starts on the latest Opus with High effort and works as an orchestrator: it plans, delegates and checks, and its subagents write the code. Model, Effort and Orchestrator are in the New session dialog, their defaults in Settings → Claude Code. Usta refuses code edits that come from the orchestrator itself; Markdown files stay open to it. Sessions from before keep working as they did.

### Changed

- One hover fill and one selected fill everywhere, selected always the stronger; one ring for what waits for you and for the focused composer.
- Buttons and fields use the kit's medium size: 26 px controls with 13 px icons instead of 19.5 px with 11 px.
- Pages share one column and one title; dialogs and the command palette have the 12 px radius; the kit's own large radius is 8.
- Every git footer reads Merge, Open PR, Commit, in that order; empty states offer one outline button.
- The command palette shows the embers mark for sessions instead of a sparkle; the Working group shows embers too.
- The command palette lists projects by name alone, under Projects.
- The Changes panel no longer repeats the session's status; the session header already shows it.
- On a session, notifications appear under the header instead of over its buttons.
- The user's message and code blocks have a hairline border; the sidebar search lines up with the nav; dots in the sidebar say what they mean in a tooltip.

### Fixed

- Enter in the New session dialog starts the session; it used to close the dialog and start nothing.
- The New session dialog stays open while a worktree is being prepared.
- The effort chip keeps its level after a restart.

## 0.1.0-beta, 2026-12-20

The first version: phases 0 to 7 of [`docs/ROADMAP.md`](docs/ROADMAP.md) (3 and 6 in part), the design pass and the living look.

### Added

- The window: sidebar with Pinned, Working and project groups, Home in attention order, the session feed, and the `Changes`, `Preview` and `Terminal` panel.
- Real terminals per session, Add project with stack detection, New session; sessions survive a restart.
- The Claude Code bridge: hooks, status line and transcript, a live feed, permission and question cards answered from the window, modes and Resume.
- Git review: status, diffs, stage, commit, revert with a backup, open a pull request, line comments, a worktree pool with merge and cleanup.
- Project profiles, approved checks after every agent turn, Run and Setup commands, the agent kit, web preview.
- The built-in MCP server with 15 tools and a screenshot gatekeeper; web and Android previews.
- Command palette, Settings, keyboard navigation, frame-time and memory measurements.
- The design pass: spacing, radius and type tokens on a 4 px grid; one outline icon set with a glyph for every action and stack; Usta's own highlighting for code and diffs; soft glow, folding rows and groups, rows that slide in; Reduce motion.
- The living look: a turquoise accent; the embers mark for a working agent; a thinking line with craft verbs, a shimmer and the seconds of the turn; a faint background of code that pulses while an agent works and lights up near the mouse; every animation on one shared 40 ms clock.

### Known limits

See [Known limits](README.md#known-limits-in-010-beta) in the README.
