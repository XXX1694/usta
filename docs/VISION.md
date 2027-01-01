# Usta — Product Vision

## What it is

A native Rust desktop cockpit for AI-driven development across many projects at once. The brain is the real, interactive Claude Code CLI (and optionally Codex) running in a terminal docked inside Usta. Usta does not replace or drive the agent. It surrounds it with what a terminal cannot show: a cross-project overview, a human-language activity feed, git review, live device and web previews, project-aware tools and deterministic quality gates.

At a glance the user always sees:

1. Which projects have agents working, finished, or waiting for a decision.
2. What each agent is working on, in plain words: "Working on AuthBloc", "Finished LoginScreen", "Reviewing", "Walking through the Login screen on iOS". Raw commands are hidden unless asked for.
3. The live git diff and the gate status.
4. The app itself: a live simulator, emulator or web page, or the requests of a backend, with the agent's cursor on it.

## Principles

- **Claude Code is the brain.** It runs as the user's own interactive session in an embedded terminal, signed in with the user's subscription. Its subagents, skills, `/goal`, auto mode and rewind are used as they are.
- **Usta observes and equips, it never puppeteers.** Text reaches the agent through an explicit user action (typing in the terminal, sending the message box, answering a card). On its own Usta sends three things and no other: the next task of the queue, as the person wrote it, also at the hours of a schedule the person set; "continue", once after a crash of such a task and once after every limit that was used up; and what a failed check of a pull request printed, where the person switched that on. A message the person put in the queue of a chat goes out when its turn comes, as it was written, also after the window was closed. The type `OwnWords` can be made in no other way, and a test holds this list (`ade-host/tests/all/ways.rs`). What Usta changes on the Mac beyond its own files it changes only after the person switched it on: with `Work with the lid closed` it asks macOS not to sleep for a closed lid while an agent works, and gives that back by itself. No tool of Usta lets an agent turn that switch; an agent with a shell on this Mac can do more than that without Usta.
- **Structured data, not screen scraping.** Usta learns what the agent does from Claude Code hooks (HTTP hooks to a local Usta endpoint), the status line JSON, the session transcript file and git, never by parsing terminal output.
- **Nobody's hands are taken.** Agents work on devices and pages of their own, never with the person's mouse, keyboard or screen. The person can take a device over at any moment, and then the agent waits.
- **Free and open.** Usta is open source and needs no paid service of its own. No key, no account and no text of a screen goes to anybody but the agent the person already uses. Usta counts one thing, how many people use it: a download of a tiny public file, at most once a day, and one named after the version, once for each version. The request carries no name and no ID. It says so before the first one, one switch in Settings ends it, and the numbers are open to everybody. What a model is not needed for, such as repeating a test, runs without one.
- **Meaning over mechanics.** Three detail levels: task, human-language activity, raw tool calls. The middle one is the default.

## Visual design

The look is called «Острова», islands of glass. The owner chose it on 2026-12-28 out of three directions drawn as working windows, asked for glass as macOS has it, and after the first drawing asked for it flat and with far less light. The window is glass: macOS blurs the desktop behind it, and Usta lays a thin wash over that. Everything a person reads or presses lies on islands: flat sheets of denser glass on the glass of the window, each one fill and one hairline. This part says why the window looks as it does. The roles and sizes are in `docs/DESIGN.md`, the components in `docs/design/components.md`, and `cargo run -p ade-ui -- --gallery` shows them all in one window.

It is built in steps, and each leaves the app whole. Built: the glass window and its three stops in Settings; the middle and the side panel as islands; a sign in its own colour for every living session; an even warm sheet under what waits; Home as islands of sessions in lanes, with an overview island beside them; navigation without a sidebar: a strip of capsules on top with a pill for every session, the projects on call, the commits and the files as tabs of the right island; and the command island: a field at the foot of Home out of which the palette grows, the message box of a session as an island of its own under the chat, the question of an agent standing on that island in place of the box; Settings as islands; and islands in motion: the panel leaves as an island, a pill and a card of Home travel to their new place. On Home the glass of the window is seen between the islands; in a session what is read is dense on purpose, and over a dark desktop in the dark look an island is told from the field by its hairline alone. `## Layout` describes what stands in the window today.

- **Flat.** No bright edge, no gradient, no shadow under an island, no button that bulges or sinks. Depth is transparency and nothing else: the field shows the desktop, an island is denser than the field, what is read for long is denser still. Only what covers other islands, the palette, a menu, an island in flight, is opaque, and only it may cast a shadow, a neutral one.
- **Black glass, not grey.** In the dark look the islands are black by their own density, and what is read for long, the chat, the diff, the terminal, lies on the densest of them. The colour of the window comes from the desktop behind it, never from a tint of Usta's own.
- **One blur.** Only the desktop is blurred, by the system. An island does not blur what is under it, so an island that covers others is opaque.
- **Three weights.** Dense for what is read, lighter for a session on Home, lightest for the strip, the capsules of Home, the list of projects, the command island and the message box. Glass is the layer of navigation and of the islands themselves; code and prose never sit on thin glass.
- **Text first.** The chat reads like a page. What the person said opens a chapter in larger type, the agent answers in prose, and what it did stands between them in quiet single lines. Nothing in the text has a box, except code and the card of an agent that waits for an answer.
- **The margin.** Times, counts, signs and who did it hang left of the text, so everything that is read starts on one line.
- **Turquoise and amber keep their meaning.** Turquoise is the agent at work and the one primary action of a screen. Amber is what waits for the person, and nothing else is amber. Red and green only say failed and passed, removed and added. A state is never told by colour alone.
- **A colour for every session, in marks and words only.** Six colours, none of them near the amber of a question, the red of a failure or the green of what passed. When a session begins it is given a colour that no living session wears, and dots of nine that none wears; with six taken, the colour that was taken longest ago. Both are kept with it for good. They stand beside its name on its pill in the strip, in the list of projects, on its island on Home, in the search and in the head of its chat, and its colour is in the mark of what its agent does, in its line of work, in the pill that says `Working` and in the line of its branch in the overview of Home. The sign wears the colour as it is written, on glass too. A working session shows it there and nowhere else: no halo, no tint. The dots run only in the head of the open session, where the window is awake anyway. A session from before this was built wears what its id gives.
- **Pills are flat.** A state that is said in a word, `Waits 3m`, `Working`, `Ready`, lies in a pill: one pale fill, no edge, no shine.
- **What waits is warm, and nothing glows.** There is no light in the window. An island that waits for the person, the open question and every other session that waits on Home, the card that waits in a session, is one even sheet with a little amber in it, from edge to edge, with no line around it. Where there is no glass (Reduce transparency, Increase contrast, a full screen, glass switched off) the sheet is plain and the open question alone has a thin amber line.
- **Islands in lanes.** On Home every session is an island of its own, in lanes by attention: needs you, working, ready. A lane stands under a capsule with its name and its count. What waits is answered inside its island. An overview island beside the lanes says how things stand: the sentence of Home, the branches, the last checks, the limits. It is the panel of Home: where it has no room it comes over the lanes when called, opaque as all that covers islands.
- **No sidebar.** Sessions are pills in a strip at the top of the window: a sign, a short name, an amber dot when it waits. The list of sessions is not a column any more. The projects, with every session they ever had, come on call over the window and go again. No word stands on the bare glass: everything in the strip lies in a capsule.
- **One command island.** At the bottom: on Home a field that searches, runs a command or carries a few words into a new session; in a session the message box; the question when an agent asks; the palette when called. The palette grows out of the island of Home and goes back into it; a question grows upward out of the message box and the chat gives way. What a key calls is simply there.
- **Icons where a word would repeat.** The role of a subagent (planner, implementer, reviewer, tester), an action and a state are outline icons from one set, with the word in a tooltip and for the screen reader. A project shows the logo of its stack, grey until the pointer is on it. The agent is Usta's own mark, the head of an eagle, never the logo of a vendor, and there is one on the screen: in the line that works.
- **Few words.** The window does not explain itself. A command is a noun or a verb, a setting is a name, an empty place is one short line with one action. What stays exact, whatever it costs, is anything about losing work, permissions, secrets and what leaves this Mac.
- **One line by default.** Details unfold where they stand, on a click. Work of one kind joins into one line, and so do several agents.
- **Movement shows where a thing came from.** Whatever opens, closes or folds follows one curve: quick at first, soft at the end, never past its place. An island rises into place, travels to the next column when its session is ready, the palette grows out of the command island. What is called from the keyboard is simply there. Hover and press change a hairline or a fill, never a position. Light runs through the words of the one line that works, and the mark beside it shows how: it reads, writes or thinks. When the work is ready its eye lights up. A finished thing folds into its result. Faint code beside the chat is lit near the pointer and moves only while an agent works; Home has none, nothing but islands lies on the glass of the window. A window where nothing happens draws no frames, and Reduce motion stills the rest.
- **It still reads without glass.** With Reduce transparency, in full screen and with glass switched off, the window is opaque and the islands are solid steps over a plain field. With Increase contrast they are solid and bordered.
- **The text stands still under the reader.** A card that comes or goes never moves the line that is being read.

## Layout

1. **The strip (top).** One line of capsules that also moves the window: Home and Projects; a pill for every living session, a pinned one first, then who needs the person, then who works, and `+` for a new one; at the right how many need the person, the limits of the plan, the search and the door of the panel. A narrow window takes the names from the pills, then folds the pills that have no room into a menu. `Projects` opens a list over the window: every project with its sessions and, folded, the earlier and the archived ones, and at its foot Commits, Files and Settings.
2. **Home (center).** A sentence instead of a dashboard: "Two need you. Three working, one ready." Every session of every project is an island in one of three lanes: Needs you, Working, Ready; under Ready follow the queue, what ended while the person was away, the sessions at rest and the quiet projects. An island is the project, the task, what happens now, the steps done, the size of the change and how long; one button where one is needed: Answer or Review. At the right of a wide window an overview island holds the sentence, the branches of the sessions, their last checks and the limits of the plan. A narrower window lets the overview go, then lays two lanes, then one. Under the lanes lies the command island: a click, a key or a letter on it opens the palette, its arrow a new session.
3. **Session (center, when one is selected).** The chat as described above, with the current task pinned at the top and the message box on an island of its own under it: mode, model and effort beside it, how full the context is, a goal. A question of the agent stands on that island, in place of the box, and is answered there; a permission or a plan comes as a card in the chat and is answered there; a card shows the whole request.
4. **Side panel (right).** `Changes`: files, diffs, a comment on a line, Stage, Commit, Open PR, Merge. `Preview`: the live screen of the project, a phone, a web page, or the requests of a backend, with the verification under it. `Terminal`: the person's own terminals in the folder of this session. `Commits`: the history of the project, my branch and the branches of the agents. `Files`: the tree of the project or of the copy a session works in. The last two stand beside Home and the page of a project too. The panel folds away.
5. **The device board (center).** One scenario on several devices at once, see D below.
6. Every part is reached by the keyboard, and the terminal is always one shortcut away but never the default view.

## How the chat view works

The chat is a view, not a different agent. Two backends feed the same timeline:

- **Claude Code (default): interactive CLI in a PTY.** Each session runs the real `claude` CLI in a PTY behind the chat. The `Terminal` tab holds the person's own terminals; the screen of the CLI comes there only when called (`Answer in terminal`, `Agent terminal` in the palette). The timeline is rendered from hook events (tool calls, tasks, subagents, permission requests, stops), the `MessageDisplay` hook and the transcript file (agent text). Text typed in the composer is written into that PTY as the user's own input, exactly as if typed in the terminal. Permission cards answer through the `PermissionRequest` hook decision. Question cards answer by sending the chosen option to the PTY; if a state cannot be mirrored reliably, the card offers `Open terminal`. This keeps the session an ordinary interactive Claude Code session on the user's plan.
- **ACP: other agents.** Gemini CLI or a command of the person speak ACP with the host of Usta (`ade-acp`) and fill the same timeline: the crate turns their words into the events of the hooks, so cards, checks, `.env` and the guard are the ones Claude has. What an agent cannot do is not shown. Codex stays in its terminal tab.

## Where ideas came from

- Paradev: the `Viewed` marks and Commit / Open PR in Changes, setup scripts per worktree, sessions that survive a restart.
- Antigravity: Home as one list across all projects, with `Review` where something is ready.
- Warp and Grok Build: the pinned task list with progress, questions with numbered options.
- Conductor: a `Run` button per session that starts the project's dev command and opens Preview.

## Daily flow

1. **First run per project:** Add project → pick a folder → Usta detects the stack, installs its hooks into `.claude/settings.local.json` and gives the agents it starts its status line and its own tools. The project stays in the list of projects.
2. **Morning:** Usta opens on Home. Its first line says how many sessions need you; under it is every session in the order of attention, then the quiet projects. Yesterday's sessions go on with one click.
3. **Start:** New session → Claude Code, Codex or a shell, in the repository itself or in a free worktree. A new session runs the latest Opus with high effort as an orchestrator: it plans, delegates to subagents and checks their work.
4. **Work:** the person writes in the message box. The chat shows what is said and, in quiet lines, what is done; every subagent has one entry with its role, its task and what it does now. Several sessions in several projects run in parallel.
5. **Decisions:** a permission or a question turns the session amber on Home and puts an amber dot on its pill in the strip, and raises a notification. The card is answered where it stands.
6. **See it run:** the agent opens the app on a simulator, an emulator or a page, and the person follows its cursor in Preview or takes over. A way through the app that passed is kept as a scenario and goes to the device board.
7. **Done:** when the agent stops, the project's checks run by themselves. A failure goes back to the agent, success makes the session Ready for review.
8. **Review:** the diff, comments on lines that go into the message box, Commit, Open PR, Merge.
9. **Evening:** the person puts the tasks of the night in the queue and closes the window. The agents work on without it.
10. **Morning:** Home says what is done, what proves it, what nobody checked and what waits for an answer.

## Built-in capabilities

### A. Claude Code bridge

- A local HTTP endpoint in Usta receives Claude Code hook events. Usta writes the hook configuration into each project's `.claude/settings.local.json` (never committed) with a per-install token, and removes it cleanly on request.
- Events used: SessionStart / SessionEnd, UserPromptSubmit, PreToolUse / PostToolUse / PostToolUseFailure, PermissionRequest, Notification, SubagentStart / SubagentStop, TaskCreated / TaskCompleted, Stop / StopFailure, PreCompact / PostCompact, CwdChanged.
- A Usta status line command receives Claude Code's status JSON (model, context, rate limits) for the context beside the message box and the plan's limits in the bar at the bottom of the window, while still printing a normal status line in the terminal.
- The transcript file (`transcript_path`) is tailed read-only for assistant text used in activity summaries.
- Human-language activity is derived without extra LLM calls: the agent's own task list (TaskCreated / TaskCompleted), subagent start/stop with the subagent type as the role, edits grouped by file and component, gate results, and an optional `report_progress` MCP tool the agent calls with one line.
- Codex sessions run in their terminal tab. A feed for them is planned; fewer details are acceptable there.

### B. Project profiles and agent kit

- Stack detection per project (pubspec.yaml, Xcode project, Gradle, package.json, Cargo.toml, go.mod, …) decides the surfaces of Preview, the suggested checks and the suggested agents.
- Agent kit management: Usta manages each project's `.claude/agents/` (Planner, Implementer, Reviewer, QA, specialists) and `.claude/skills/`. A library holds the user's ~20 specialist prompts; an importer turns plain prompt files into skills with a one-line description, so Claude Code loads full skill content only when a task matches.
- Deterministic gates from `.ade/config.toml` (cargo check, flutter analyze, linters, builds, unit tests) run as a Stop hook: when the agent declares it is done, Usta runs the checks with zero LLM tokens; on failure the hook returns the raw errors so the agent keeps working. Results show in the chat, on Home and in the list of projects.

### C. Reusable worktree pool

- Fixed pool of warm slots per project (default `max_slots = 2`, configurable 1–4) under `~/.ade/worktrees/<project_hash>/slot-N`; each slot can host its own agent session in the dock.
- Single-task mode works directly on the main repo.
- That limit counts the copies of the sessions a person starts; the queue keeps up to twelve of its own beside them, a task of it that ended holds its copy until the person has looked at it, and where a press or a look gives a copy back the refusal names whose: a new session names who only answered and offers to free them, a waiting task of the queue names the ended task to look at, while a task that began and found no copy only says so.
- Finished, merged slots are recycled (fetch, reset, switch branch) and keep their warm build caches. Shared cache env vars (`PUB_CACHE`, `GRADLE_USER_HOME`, shared DerivedData, `CARGO_TARGET_DIR` where safe); new slots are seeded with APFS copy-on-write (`cp -c -R`).
- Background GC of stale worktrees; disk usage per slot in the project's settings.

### D. Live devices, the agent's cursor and the board

Usta's own MCP server gives the agent one set of tools for iOS, Android and the web: open an app, read the screen as a tree of elements, tap, type, swipe, press a key, check. The person sees the same screen, live, in the same window.

- **The device's own picture, not a recording of a window.** The iOS Simulator gives its framebuffer to a helper process, the Android emulator its stream over gRPC, a page its screencast from a headless Chrome. No window of a simulator has to be open, no permission to record the screen is asked for, and no app is installed on the device. When the best way is not there, Usta takes a slower one and says so. A picture nobody looks at rests.
- **A screen to use.** Touches, two fingers, the wheel, typing in any script and the device's buttons go straight to the device.
- **The agent's cursor.** It goes to the element, frames it, presses, types and says in a few words what it does. Every subagent has a sign and a colour of its own. A password is never shown and never kept.
- **Taking over.** A touch or Take over gives the screen to the person, the agent waits, and it reads the screen again before it goes on. The line under the screen always says who has it.
- **Scenarios.** What the agent did once and what passed becomes a readable file in the project, `.ade/scenarios`, and is repeated without a model. Secrets are named in it, never written.
- **The device board.** One scenario runs side by side on simulators, emulators and pages, in light and dark, with large text, in another language or turned. Where devices part is what stands out. How many run at once comes from what this Mac was measured to carry; the rest waits in a queue that is shown. The report has the failed step, its picture and the seconds before it.
- **Fast.** The aim is that a test looks like a quick hand: many steps in one turn of the agent, and a window that never stutters while it happens.
- **The screenshot gatekeeper.** The agent reads trees, not pictures. A picture is refused on the way, allowed once after a failure and once after everything passed.

## Subscriptions

- Claude: the embedded `claude` CLI is the user's own interactive Claude Code session on their plan. Usta never extracts or reuses its credentials.
- ChatGPT: the embedded `codex` CLI signed in with ChatGPT.
- Usta is open source, and everybody who runs it uses their own CLI sessions or API keys. It never offers a Claude.ai login and never proxies plan credentials.

## Target user and machine

One power user on an Apple Silicon Mac running several projects (backend-only, frontend-only, mobile, full-stack) with Claude Code and optionally Codex installed. Optional tools (Xcode, AXe for the agent's hands on iOS, the Android SDK, Chrome) may be missing: Usta then says what is missing and works without it.
