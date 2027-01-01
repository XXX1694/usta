# Usta feature map

What Usta can do, from the side of the person who uses it. Agents read it to know what to drive and what counts as a proof. People use it as the list for a full look over the app.

One file for one area, all with the same four headings. Where a capability lives in the code, which test holds it and which version brought it stands apart, in [sources.md](../sources.md), so that these files stay about the app and not about its insides.

## Baseline preconditions

- One command plays everything here and answers with the path of the picture: `scripts/play.sh`. `scripts/play.sh feature <name or number in this list>` plays one feature, from `scripts/shots/map/`; a feature without a picture says why after `No picture:`. `scripts/play.sh scene <name> [order]...` opens one still state of the demo and plays the orders, `scripts/play.sh steps <file>` plays a file of `scripts/shots/`.
- It plays a debug build with the driver and builds it first by itself: `cargo build -p ade-ui --features driver`, a second when nothing changed. `--as-it-is` plays the program that is there, `--program <path>` another one; a program without the driver is refused with that command. Any other build or test of `ade-ui` replaces the program.
- No window on the screen. The driver draws without one and never takes the mouse, the keyboard or the foreground.
- A scene is one still state with invented projects. A recipe that begins with `# ground shop` works in a real project made for it. Each run has a home, a store and a temporary folder of its own, gone when the picture is there.
- Never the history of a person, a real project, the installed Usta, a real server or somebody else's containers.
- English, the look `black`, 1440x900 and reduced motion, unless the recipe says otherwise: `--tongue`, `--look`, `--size`.
- A recipe starts from a fresh start of its scene.

## Driving conventions

- An order is one line: `key cmd-k`, `click id:bar-settings`, `type words`, `move id:…`, `scroll id:… 0 -2000`, `resize 880 640`, `wait 900`, `next 1`, `screenshot /tmp/a.png`, `quit`.
- Point at `id:` before `label:` or `role:`, and never at a position on the screen.
- An id with a session in it ends with the id of that session, as `id:home-card-00000001-0000-4000-8000-000000000000`. In a recipe `…` stands for that end.
- The clock belongs to the script, in a scene and in the story `minute` alike: it stands at one moment of one day and moves only by `wait`. `wait 27000` passes in a moment, and two runs of one script give the same picture, byte for byte. `rest` passes on the wall, and a film of two runs is not always the same bytes.
- A recipe that names a file of `scripts/shots/` is played by `scripts/play.sh steps <that file>`. The other steps were written from the code and the tests and wait for their first run: correct them here when they are wrong.
- Never weaken a recipe to make it pass. What cannot be reached goes under `Gotchas` with the reason.

## Proof and skip reporting

- Show the act and the state after it, not only the last picture.
- Name the sub-feature and the way in that was used. Another way in was not proven by it.
- A change of files, of git or of a setting is proven by a second look: the file, `git status`, a new start.
- The demo proves the window. It proves nothing about devices, Docker, GitHub, Claude Code or the disk.
- Say what was skipped and what it needs: an account, a device, a phone in the hand, the ears of a person.

## What a release does not show

A door in `crates/ade-ui/src/closed.rs` keeps an unfinished part out of a release: out of the window, the palette, the menus and Settings. A debug build shows it. The doors that are shut stand here, one row for each, with the file of the feature behind it. No door is shut now.

| Door | Behind it |
| - | - |

## Full sweep

Walk the list below from top to bottom and end with [multi-surface-journeys](multi-surface-journeys.md).

## First minutes

- [first-start](first-start.md): From an empty Mac to the first answer.
- [demo](demo.md): `See a demo` opens a second window with invented projects and tells one minute of work: a task, two helpers, all projects on Home, a live phone, the night queue and its morning, a question, green tests, a commit.

## The window

- [window-frame](window-frame.md): One window with a strip of capsules on top, a middle and a side panel.
- [status-bar](status-bar.md): One line of 24 points at the bottom says where the person is and how the machine is: branch, edits, checks, pull request, context, services, queue, agents, limits, version.
- [command-palette](command-palette.md): One field finds files, sessions, projects, commands, words said in old conversations, saved decisions and servers.
- [shortcuts](shortcuts.md): Every command with a key can get another one, and the whole window can be used without a mouse.
- [quitting](quitting.md): Leaving never loses work in silence.

## Home and what waits

- [home](home.md): The first page of every morning: one sentence says who needs the person, below it stands every session of every project in the order of attention.
- [triage](triage.md): One key leads from one matter to the next, over all projects: requests, questions, what fell, changes to read, pull requests.
- [queue](queue.md): Tasks that run without the person, two at a time, each in a worktree of its own, also with the window closed.
- [morning](morning.md): Home tells what the queue did: a ladder of bars on one scale from the evening to now, what is checked, what is not and why something stopped.
- [schedules](schedules.md): A task that comes back by itself: on weekdays, every day or on one day of the week, at an hour.
- [menu-bar](menu-bar.md): With the window closed, a sign in the menu bar of macOS says how many agents work and who waits, opens Usta on the one who waits, and takes an answer where Home would take it.

## Sessions

- [new-session](new-session.md): A form that begins with the question `What should Claude do?` and starts an agent in the project folder or in a worktree of its own.
- [session-list](session-list.md): The pills of the strip and the list of projects: order, pin, rename, archive, delete, resume, earlier sessions.
- [two-sessions](two-sessions.md): A second chat beside the first, which one hears the keyboard, closing a column.
- [other-agents](other-agents.md): Codex and a shell in the terminal; Gemini CLI and own agents in the chat.
- [variants](variants.md): One task is done by two to four agents, each in a copy of its own, and stands compared side by side.
- [phone](phone.md): `Send to phone` links a session with the Claude app through Remote Control of Claude Code.

## The chat

- [message-box](message-box.md): The box under the chat takes words, files, commands and a goal, waits when the agent is not ready, and holds the choice of model, effort and permissions.
- [voice](voice.md): Press ⌘D in any field of plain text and speak: the words appear in it as they are said, recognized on this Mac, in the language that is heard.
- [chat](chat.md): The chat reads like a page: the message is a chapter, the answer is text, what was done stands between them in quiet lines that unfold.
- [line-of-work](line-of-work.md): Every request of a chat is a dot on one line under its head, and the shape of the dot says what came of it.
- [cards](cards.md): When an agent waits, a card stands in the chat with the whole request.
- [guard](guard.md): A guard looks at every command before it runs, in every mode, also in Auto.
- [team](team.md): When one agent sends others, a tab shows who called whom, what each does, for how long and what it brought, and opens over the whole window as a score in time.
- [side-talk](side-talk.md): Asks Claude something while the agent works.
- [continue-separately](continue-separately.md): A second session with the same conversation up to one message.
- [go-back](go-back.md): Every message leads back to the files as they were before it.
- [rules-from-messages](rules-from-messages.md): What the person has told an agent twice becomes a rule of the project with one press.
- [drawings](drawings.md): Claude draws a diagram, a chart or an illustration, and Usta shows it in its own look without a browser.
- [proof](proof.md): When an agent finishes, one line says what was checked and what was not.
- [troubles](troubles.md): A used up limit, a lost network, an expired sign-in, a crash: the chat says what happened in plain words, with one button that helps.

## Changes and Git

- [changes](changes.md): The panel shows what differs from the last commit, whoever changed it: files, lines, pictures.
- [commit-and-push](commit-and-push.md): One button at the foot of Changes is always the next step of the work: Commit, Push, Open PR, Merge or Get them.
- [pull-requests](pull-requests.md): From the form to the merge without leaving Changes: checks, their logs, comments, a merge after one question.
- [commits](commits.md): The history of the project stands under the sessions: my branch, the branches of the agents, what is on the server and what is only here.
- [collisions](collisions.md): Two sessions that change the same lines are told on Home before the merge, with the places.
- [why-this-line](why-this-line.md): A click on a line of Changes tells the message it came from, what the agent said before the edit and what was checked after it.

## Code

- [files](files.md): The tree of files is a tab of the right island, with what git says of them and where an agent reads or edits right now.
- [editor](editor.md): Tabs, saving, unsaved text after a crash, two areas, search in the file, folds, marks of git.
- [project-search](project-search.md): Finds a word in every file, shows every place before it changes, and takes the whole replacement back with one undo.
- [language-servers](language-servers.md): Errors, definitions, uses, new names and fixes from the language servers that stand on this Mac.
- [vim-keys](vim-keys.md): The editor understands Vim: commands, insert, visual, motions, objects, counts, registers, the dot, search and the commands after a colon.
- [merge-conflicts](merge-conflicts.md): A merge that stopped: mine, theirs, both, by hand, giving it up.
- [agent-in-the-code](agent-in-the-code.md): Following the agent, joining edits in one file, both texts when they meet, lines into the message.

## The project

- [projects](projects.md): Adding a folder, its stack, its page of settings, its place in the list, taking it out.
- [project-trouble](project-trouble.md): A folder that moved, a disk that is away, no rights, broken settings, a folder of a stranger: the project says what stands in its way, with the button that repairs it.
- [run-the-app](run-the-app.md): One press starts the project with the command Usta knows, and Preview opens at the address the server names.
- [checks](checks.md): The own commands of a project run when an agent says that it has finished.
- [knowledge](knowledge.md): Everything Claude reads before the first word stands in one place, with its weight in tokens and whose it is: rules, memory, skills, agents, servers, hooks, decisions.
- [agents-and-skills](agents-and-skills.md): The helpers of a project and what they know: taken from a library, written by hand or made out of prompts.
- [worktrees](worktrees.md): Copies of the project for agents: the list, the limit, files that come along, what is never thrown away.
- [own-databases](own-databases.md): Two sessions of one project no longer spoil each other's data: every worktree gets a copy of the Postgres, MySQL or SQLite of the project.

## Screens and services

- [preview](preview.md): The iPhone simulator, the Android emulator, a real phone, a web page or the requests of a backend stand in the panel.
- [point-at-element](point-at-element.md): The person points at an element of a live screen, and it stands in the message as a small picture with its name.
- [device-board](device-board.md): What an agent did once and what passed becomes a file and is repeated without a model, on several devices at once, in light and dark, with large text or in another language.
- [before-and-after](before-and-after.md): When an agent has played a saved scenario, the end of its turn says how many screens look different, and a curtain shows the two pictures.
- [services](services.md): The containers of the compose file of a project: what is healthy, what fell, their ports and logs.
- [server-logs](server-logs.md): A command that shows the log of a server is written once and starts only on a press.
- [terminals](terminals.md): The own shells of the person stand in the panel, in the folder of the session.

## Settings and upkeep

- [settings](settings.md): One page of islands that applies at once, with a list of its chapters and a search: new sessions, Claude Code, connections, look, terminal, editor, system, projects, usage, shortcuts, Usta itself and what stays on this Mac.
- [look](look.md): Six themes, own ones, an accent, a font, a density, a size of the text and three languages.
- [notices-and-sounds](notices-and-sounds.md): Usta calls the person when a session needs them, is ready or has stopped, and only when they look elsewhere.
- [connections](connections.md): What Claude and Usta are connected with: GitHub, GitLab, Docker, and every MCP server of a project as a card with its state, its source and its tools.
- [usage](usage.md): Where the money of the last 7 or 30 days went, by project, model and session.
- [updates](updates.md): A new version is loaded ahead, checked and put in place when Usta is closed or by one press.
- [open-counter](open-counter.md): Usta counts one thing, how many people use it, says so first and can be switched off.
- [only-on-this-mac](only-on-this-mac.md): How many times a week each large part was opened and what was in the way that week, kept for the person alone and sent nowhere.
- [about-and-report](about-and-report.md): The versions of everything, and a report in the words of the person with exactly the text that goes with it.
- [history-and-log](history-and-log.md): What is kept on this Mac, a damaged or newer history, the log.
- [local-model](local-model.md): If Ollama runs on this Mac it can name sessions, draft commits and sum up what was done.

## Multi-surface journeys

- [multi-surface-journeys](multi-surface-journeys.md): Ways that cross several of these files: a task to its merge, a night, a restart, one word in five places.

## Entry contract

Every feature file begins with its name and one paragraph. Four headings follow, in this order:

1. `Sub-features`
2. `How to get to it (user POV)`
3. `Driving it with the driver`
4. `Gotchas`

Whoever changes what a person can do changes the file of that feature in the same commit, and its rows in [sources.md](../sources.md). `crates/ade-core/tests/all/feature_map.rs` finds a file that is not in this list, a test, an id, a scene or a folder that is gone, an order of a picture that points at an id that is gone, and a door that was opened or shut.
