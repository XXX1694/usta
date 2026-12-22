# Changelog

## Unreleased

### Added

- The app icon, dark and light, as SVG, PNG and `.icns` (`assets/icon`), and a link preview image for the repository (`assets/social`).
- The license: MIT or Apache-2.0, at your option.
- The design system: `docs/DESIGN.md` (colour roles, type, spacing, radius, depth, motion, icons, components and words) and `ade-ui --gallery`, a window that shows every token and component and touches no data.
- A project shows the colour logo of its stack (Flutter, Swift, Next.js, Go and 26 more) in the sidebar, on Home and in the project header, and its silhouette in the command palette.
- A new Claude Code session starts on the latest Opus with High effort and works as an orchestrator: it plans, delegates and checks, and its subagents write the code. Model, Effort and Orchestrator are in the New session dialog, their defaults in Settings → New sessions. Usta refuses code edits that come from the orchestrator itself; Markdown files stay open to it. Sessions from before keep working as they did.
- Every subagent has a block of its own in the feed: its task, its state, how many steps and how long, what it does now, and its report. Several at once read as one stack.
- A permission card shows the whole request: a command with a line count and a scroll, a change as a diff, a plan as text. Hidden characters are spelled out. A denial can say what to do instead, and a card says which subagent asks.
- Stop (`Esc` in the composer, `⌘⇧.` anywhere), earlier prompts with `↑`, a button to the latest message, a draft per session, Undo after a discard.
- Earlier sessions under every project, in the command palette and on Home; rename, end, archive and delete a session from its menu.
- The window remembers its place, columns, pins and folded groups. The macOS menu bar has Edit, View, Session, Window and Help.
- One Usta per data folder: a second one says so and closes.
- Preview is a live screen you can use: touches, drags, two fingers with Option, the wheel, typing in any script and the buttons of the device, on a flat drawing of the device itself. A web page takes the mouse and the keyboard too.
- The agent's cursor on that screen: it goes to the element, frames it, presses, swipes and types, says in a few words what it does and shows the result of a check. Every subagent has a colour and a shape of its own. Passwords are never shown.
- Take over: touch the screen, type into it or press Take over, and the agent waits. Give back, or a quiet moment, lets it go on. The line under the screen always says who has it.
- The device board: one saved scenario runs on several simulators, emulators and web pages at once, without a model. Every lane shows its live screen and its step; the row where devices part is the only bright one. A run can be started from Preview, from the new Scenarios tab of a project, from the palette (`⌘⇧D`) or by the agent, with variants of theme, text size, language and orientation. How many devices this Mac runs at once is said in words. The report shows the failed step with its picture and the seconds before it, and goes to the agent as a draft.
- The window works without a mouse: cards, question options, session rows and their menus, feed rows, subagent blocks, Tasks and Home.

### Changed

- A new look: surfaces that step from dark to light, one line for the three column heads instead of an empty title bar, two-line rows for active sessions, Home as grouped rows under a headline that says whether anything needs you, amber for what waits for you and turquoise for the agent, larger text for what is said and quieter rows for what is done.
- Changes puts the file name first, shows one line number, wraps between words and drops the raw `@@` lines.
- The New session dialog, Settings, the command palette, the project page and every question share one layout.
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
- A message written in one session no longer follows you into another, and `/clear` clears the session it was asked for.
- A subagent's permission card stays open when the main agent stops or is spoken to; checks wait until the subagents are done; their reports are not shown as your messages.
- Approve on a plan card reaches Claude Code.
- A failed commit keeps its message, and a commit whose hook hangs is stopped after ten minutes.
- A repository made during a session is noticed; an ended session keeps the numbers it ended with; checks no longer look running after a restart.
- A worktree session that becomes ready does not take the screen from you.
- Removing a skill never deletes through a link that leaves the project; a full disk no longer loses a batch of history; a recycled worktree is always backed up.
- A click on a notification or in the command list no longer reaches the button under it.
- Enter on Cancel never deletes, ends or renames a session.
- A request nobody answered for an hour, or while the Mac slept, stays open and points to the terminal, so the next message cannot approve it by accident.
- After a stop, later messages leave the queue again; a new message does not overtake it.
- The feed shows the newest rows after a moment of heavy load; quitting waits for the history to be stored.
- A web dialog no longer blocks the page for the agent, a rotated Android screen takes touches where you see them, and an emulator that Usta started is ended with it.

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
