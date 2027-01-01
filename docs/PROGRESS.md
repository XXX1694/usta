# Usta — Progress

What a session needs at its start: where the work stands, how to run Usta, what only the owner can do, what is known and not repaired. It stays short: `ade-core` `short_reading::` fails when it grows past 500 lines.

What was decided, measured and left, release by release, is history and lives in `docs/history/`. Nobody reads it whole: the table at the end says which file holds what, and `git grep -n '<word>' -- docs/history` finds the line.

## Current focus

One release at a time instead of many small ones (the owner, 2026-12-26). 0.13.0 carries the look the owner chose on 2026-12-28 to its end, islands without a sidebar and their motion, and what the open issues asked for that needs no hand of the owner: phones on a cable, a voice, the chat, the night, the MCP servers. What it could not prove needs that hand: a real phone (Б-87), a live microphone (Б-75), a closed lid (Б-48), the blur behind the window (Б-42). 0.13.1 is what the owner asked of the voice after the first day with it. 0.14.0 is what the backlog held that needs no hand of the owner. 0.15.0 is the rest of it: the ideas that had waited as drafts (the cards of MCP servers and the feed of their calls, links to sessions, a comment for the issue, the words of a commit, the night as a picture, themes of the community, the sign in the menu bar), what was left of installing and leaving (Б-38) and of the third walk (Б-41), one command to see Usta and a daily walk of the feature map (Б-25, Б-26), a week that is counted on this Mac only (Б-72, Б-73), and tests that failed once, with what three of them found in the program. What it could not prove needs the same hand: a real menu bar (Б-30, so the sign ships switched off), a link that macOS hands over (Б-67), a real MCP server (Б-95), a real comment on GitHub and GitLab (Б-68), a signed build that hangs (Б-38); see Needs the user 11 to 14. What is decided and not out yet is the open GitHub Issues of the backlog. What each holds is in `.ade/runtime/super-plan/GENERAL.md`, the measure of every part in `PROMPT.md` beside it (both local). Where they and `docs/ROADMAP.md` differ, they are the newer ones.

The map of everything a person can meet is `docs/SCENARIOS.md`, with the status of every row. What is known and not repaired stands in Known issues.

Whoever resumes starts from Needs the user and Known issues. The phases 0 to 7 of `docs/ROADMAP.md` are built; what of them still waits for the owner is Needs the user 5 and 10.

## How to run

`./scripts/check.sh` is the whole check; `cargo run -p ade-ui` opens the real store in `~/Library/Application Support/Usta/usta.db`; `--demo` plays the scripted feed with no store; `--data <file>` uses another store; folders given as arguments are added as projects; `--smoke` never opens the user's store.

## Working notes

A note that a test, a script or a skill says is only a pointer here.

- `cargo` is not on `PATH` inside agent shells; start every command with `. "$HOME/.cargo/env"`.
- Verified GPUI Kit facts are collected in `.ade/docs/api-notes.md`; read it before any UI code.
- Verified `alacritty_terminal` 0.26.0 and GPUI painting / key / IME / mouse facts are in the two Terminal sections of `.ade/docs/api-notes.md`.
- Verified Claude Code facts (hook payloads, decisions, modes, transcript lines) are in `.ade/docs/claude-code-notes.md`.
- Looking at the app without taking focus, the orders of the driver, the clock of a script and films: `.claude/skills/verify-usta/SKILL.md`. Element ids are in `crates/ade-ui/src/ids/`. Only the kit's scroll bars read the real clock (`gpui-base` `scrollbar.rs`), so a script lets them fade before a still and before a recording.
- The driver also runs on a socket: `GPUI_KIT_DRIVER=socket:<path>` and one command per connection (`printf 'click id:composer\n' | nc -U -w 4 <path>`), which lets a check look at a screenshot before the next step. The socket path must stay under about 100 characters.
- One command does all of that for whoever only wants to look: `scripts/play.sh scene <name> [order]…`, `feature <name or number>`, `steps <file or ->` or `list` builds the program with the driver, plays it in a home and a store of its own and prints the path of the picture; what every order answered lies beside it as `<picture>.log`. `scripts/map-walk.sh [<since commit>]` plays the scenarios of the features a change touches and runs the tests that hold them.
- A driven run never puts a window on the screen, a build without the driver refuses a script, and every window comes through one door: `offscreen::tests::` in `crates/ade-ui/src/offscreen/mod.rs` (`a_build_without_the_driver_never_opens_a_window_for_a_script`, `a_script_of_our_own_never_runs_without_the_driver_beside_it`, `every_window_comes_through_this_door`).
- A new `--data` folder has no `layout.json`, so the side panel is hidden there; click `id:session-panel-toggle` or write the file first when a script needs it.
- Frozen states of the demo: `--demo --scene <name>`, the names are `Scene::name` in `crates/ade-core/src/demo/scene/mod.rs`. The data is in `crates/ade-core/src/demo/scene/` (roles, beats and cues; ids and times never change), `crates/ade-ui/src/stage/` sets it up: stand-in agents so the composer is live, a stand-in git view made of the edits in the feed, and the answers to cards and messages. `time::hold` stops the wall clock.
- Harbor's phone in the demo is a real `Device` behind a `Machine` (`ade_devices::DemoPhone`, `ade_mcp::DemoMachine`). Its screens are HTML in `crates/ade-devices/assets/harbor/`; `render.sh` there draws the PNG files again.
- `ade-ui` is a library plus a thin binary so that window tests can build the real `Shell`. Shared window-test helpers are in `crates/ade-ui/tests/all/support/mod.rs`.
- A UI test that runs a real PTY calls `support::use_plain_shell` first: it allows wakeups from the PTY thread (`cx.executor().allow_parking()`), binds the terminal keys and makes sessions use `/bin/sh` instead of the login shell. Tests never start `claude`: they start sessions with `AgentKind::Shell`.
- Test windows are built under the kit's `Root` (`support::open`), because dialogs and notifications need it.
- A live check with the real `claude` needs a folder Claude Code already trusts; a trust prompt is the user's to answer. Adding a project writes hooks into its `.claude/settings.local.json`, so after a check in this repository remove that file again (it is ignored by git and did not exist before).
- UI tests that need an agent use `support::use_fake_agent`: a shell script in the place of the login shell that records its arguments and `USTA_SESSION` to files and then echoes its input with `cat -v` in raw mode, so `^M` and `^[[Z` are visible on the screen.
- A global `cx.on_action` handler runs while the window that got the key is being updated, so it cannot update that window through its handle; wrap the work in `cx.defer` (`crates/ade-ui/src/shortcuts/`).
- Build output of `ade-ui` can still grow with rebuilds with and without `--features driver`, above all with `CARGO_INCREMENTAL=1`; `cargo clean -p ade-ui` gives it back and costs one rebuild of that crate.
- Worktree tests use `crates/ade-ui/tests/all/support/yard.rs` (a repository, a data folder and a pool under a temporary folder); the pool never touches `~/.ade` in tests.
- Device drivers are tested against stand-in `adb`, `emulator`, `xcrun` and `axe` programs (`ade-devices/tests/all/support`); the web driver also against the real Chrome in every test run (`tests/all/web_live.rs`). The real emulator check is kept out of the normal run because it boots the emulator: `cargo test -p ade-devices --test live android:: -- --ignored --nocapture` (45 s on this Mac, shuts the emulator down again).
- Usta's tools can be called without an agent: start the app with `--data <file>`, create a session, then feed JSON-RPC lines to `ade-ui --mcp --home <folder of the store> --session <session id>` (`initialize`, `notifications/initialized`, `tools/call`). A headless agent of your own attaches the same way: `claude -p "<task>" --mcp-config '{"mcpServers":{"usta":{"command":"<path to ade-ui>","args":["--mcp","--home","<folder>","--session","<id>"]}}}' --allowedTools "mcp__usta__*"`.
- At a release the first three to seven points of the version stand in `CHANGELOG.md`, `CHANGELOG.ru.md` and `CHANGELOG.kk.md`, as many in each, the English ones within 1,000 letters as `scripts/release/whats-new.sh <version>` counts them: `ade-ui` `release_words::` fails otherwise, and the script says on its error output which point did not fit.
- A test, the driver and `--smoke` never light the sign in the menu bar: `--menu-bar unseen` builds its menu with AppKit without a status item and prints it.
- `USTA_LOOK` takes the path of a theme file in a driven run, and `scripts/themes.sh` takes the picture of every theme of `themes/`. `USTA_STAGE_SERVICES=linked` gives a scene MCP servers with their sources, a count of tools and five calls in the chat, so Connections and the feed of calls can be pictured. `USTA_STAGE_WEEK=asks` lets nobody of a scene work or wait and puts the first start thirty days back, for the picture of the card of the week.
- A picture inside a flexible area must not rely on a percent height: `img` takes its height from its width and the picture's shape when the percent cannot be resolved, and a tall picture then paints over what is below it. `panel/live.rs` places it absolutely inside a box that has its bounds from insets.

## Needs the user

Each entry: what is blocked, why, the exact command or action that unblocks it.

1. **`cargo` on `PATH` — optional.** Rust is installed in `~/.cargo/bin`. New terminals pick it up; in an already open one run `. "$HOME/.cargo/env"`.

2. **`timeout` — optional.** `CLAUDE.md` runs the smoke check as `timeout 60 cargo run -p ade-ui -- --smoke`. Unblock: `brew install coreutils`. Without it: `cargo build -p ade-ui && perl -e 'alarm 60; exec @ARGV' target/debug/ade-ui --smoke`.

3. **AXe — settled.** `axe` 2.3.0 is installed, and Usta's iOS tools have run on a real simulator with it (iPhone 17 Pro, iOS 26.4). It reads the screen and is the agent's hand; the live picture and the person's touches do not need it.

4. **scrcpy — a decision of the owner.** An emulator does not need it. The live video of a real Android phone uses the scrcpy a person installed (`brew install scrcpy`); whether its server goes into the image of Usta or is downloaded on demand is open (Б-84).

5. **Codex CLI and ChatGPT login — needed for Codex sessions and for Codex chat mode (Phase 3 is `Partial` because of it).** `codex` is not on the login shell's `PATH`, so New session lists it as `not installed`, and the ACP adapter `@agentclientprotocol/codex-acp` cannot be run or verified without it and a signed-in ChatGPT account. Unblock: `npm install -g @openai/codex` (or `brew install codex`), then `codex login` in a terminal and `codex --version`. After that Codex sessions run in the session's terminal tab at once; the chat timeline for Codex still has to be built and checked against the real adapter.

6. **htop — optional.** Phase 2 names `htop` as a check; it is not installed. Unblock: `brew install htop`.

7. **System notifications — optional.** macOS delivers them only for an app that runs from a bundle; under `cargo run` they are dropped (the log says `system notifications disabled: not running from an app bundle`) and only the in-app notification shows. Unblock: nothing to install; they start working once Usta runs from an app bundle. `scripts/bundle-macos.sh` builds `target/bundle/Usta.app` and `Usta-<version>.dmg` (2026-12-20), so they work from that app. `Settings`, `System notifications` turns them off altogether.

8. **Screen Recording permission — settled, not needed.** The live picture of a simulator is its own framebuffer (`docs/history/PROGRESS-decisions.md`, No ScreenCaptureKit).

9. **Google Chrome — needed for the web tools.** It is installed on this Mac. Where it is missing, `list_devices` and Preview say so. Unblock: `brew install --cask google-chrome`.

10. **A device run inside the dock — the last unseen part of Phase 6.** The agent's use of Usta's tools was seen with a headless `claude -p` attached to a Usta session; inside the dock Claude Code first shows a permission card for each tool, and only the user may answer it. Unblock: `cargo run -p ade-ui -- <folder of a web project>`, start its dev server, `New session` with Claude Code, type `Open http://localhost:<port> with Usta's tools, check that the page shows its title, and report it with verify_begin, verify_check and verify_finish`, then click `Allow` on each `mcp__usta__…` card (`Allow always` keeps one tool allowed). Or, to see it without cards: `Settings`, turn on `Allow device tools` before starting the session; that is the user's switch and no check here turned it on. Preview, tab `Web`, shows the page and the QA card while it runs.

11. **The tap of Homebrew (Б-29) — a new public repository, which only the owner makes.** The cask and what follows the releases lie in `homebrew-usta/`; nobody can install from it yet, so the READMEs say nothing of Homebrew. Unblock, in a checkout of Usta once `beta` holds the folder: `git fetch origin beta && tap="$(git commit-tree -m 'The tap of Usta' origin/beta:homebrew-usta)" && gh repo create XXX1694/homebrew-usta --public --description "Homebrew tap of Usta" && git push https://github.com/XXX1694/homebrew-usta.git "${tap}:refs/heads/main"`. Then the line `brew install --cask XXX1694/usta/usta` goes into the three READMEs and the feature map, and the issue is closed.

12. **The sign in the menu bar (Б-30) — the eyes of a person.** It ships switched off. Unblock: in an installed Usta turn on `Settings` → `System` → `Sign in the menu bar`, start a session, close the window and look: how the sign looks in a light and a dark bar, where macOS puts it, that a press on a session opens the window in front, that `Allow` there answers the card. Until somebody has looked, it does not come by itself.

13. **What only an installed, signed Usta shows (Б-38, Б-67, Б-95).** The three trials of installing and leaving (a real hang after `Restart`, a host that outlives the exchange, a leave beside a real Claude Code): the steps stand in `docs/history/PROGRESS-0.15.md` under "For the owner on a Mac". A link: `open "usta://session/<id>"`, once with Usta open and once with Usta closed. Before a release, on a Mac where the real `claude` is signed in: `./scripts/person/namesake.sh`, which asks one question of the cheapest model and must end with `NAMESAKE_OK`; no workflow runs it, `CLAUDE.md` → Release names it.

14. **Settings of the repository and what goes out in the owner's name.** Labels for the forms `Problem` and `Idea` and whether Discussions are on (Б-66); a required check for the verdict of a review (Б-64); the description of the repository on GitHub, which still names everything at once (Б-39); entries in catalogues, nothing was sent (Б-71); one real comment into an issue of GitHub and of GitLab (Б-68); whether the names of the functions leave a release, 6.1 MB less to download against a panic without names, the work waits on `super/bc-ship-names` (Б-31).

## Known issues

Gone through against the code on 2026-12-26, on 2026-12-28 for 0.12.0 and on 2026-12-31 for 0.13.0 by what the notes of their branches named, on 2027-01-01 a sample of these lines was held against the code one by one, and the same day the lines of 0.15.0 came and went by the notes of its branches: what was repaired is gone from here, what is known and alive stands in one line each. The reasons and the numbers of what came with a release stand in the history of that release, see Where the history is.

**To repair**

- Pictures under `captures/<session>/` go by age (30 days) and not with their session.
- Patches in `.git/usta/reverted/` are pruned only when something is reverted again.
- A push by hand does not pause the repair of a PR, a message does.
- The window and the host each ask the server about a PR that Claude mends.
- A selection in the terminal stops at its edge.
- In a diff a text over several lines (`"""`, a backtick) has its colour only on its first line, unless the hunk begins at the first line of the file. A hunk that begins inside a comment starts as code.
- Reports of `/loop` and of Claude Code's own schedules look like messages of the person.
- `Stop` is offered for a commit and a push only: a merge, `Get` and `Discard all` have none.
- A question of several answers with a comma in a label still goes to the terminal: the one line Claude Code takes could not be told apart. Home does not offer such a question.
- The row of a failed agent of the team shows only why; the next step stands on its page and on the plate under the pointer.
- While a commit of four files or more leaves, the heads of its files fly to the rows of the index and may lie over each other for a frame; no test looks there, and `docs/screens/pr.gif` is older than the repair for up to three files.
- The line of a team, the row of a helper and the palette still cut their words; `Answered`, `Stopped` and `Failed` are signs that are cut; the first frame of the tick of a ready session is an empty place.
- The 8 px of the line of a night task on Home outside its inner row take the click and show no press (`home/night/rung.rs` on `home/line.rs`); the island of a session has no such edge since 0.13.0. The rows that take the kit's plain hover (files, the team, the board, slash commands) have no pressed ground.
- Six dialogs without an entrance of their own (the large picture, the large drawing, the errands) still slide down from the top edge, as the kit does.
- The panel in a window of its own, the window that refuses a second Usta and the title bar of the gallery are not glass.
- A knock-out inside a pane (the foot of the chat, sticky heads, the strips of Preview) is 3 to 4 levels darker than the sheet around it over a bright desktop in the dark look, and as much lighter over a dark one in the light look. A second chat that closes is still a strip of its sheet's solid colour for its 360 ms; the side panel leaves as an island.
- Install and update, what is left of Б-38: a line in `.git/info/exclude` from 0.11.0 or earlier goes only by the button `With that line` and stays while a worktree needs it; a settings file that was closed for writing after Usta had written its lines is still written through; a worktree moved by hand is found only beside its old place or beside the project; an earlier Usta on the same data folder does not know the word of a leave and writes its lines back; a leave that fails after its word was written keeps the word, so the row says that Usta stays out while its lines still stand; in a project Usta was taken out of a copy of a variant cannot be kept for long and stays in its slot; the word of a folder that is no project of Usta any more and was never removed through Usta stays in the data folder; the halves that live in `ade-release` wait for a Mac.
- A leave of a project in a folder made by `git init --separate-git-dir` does not know its worktrees and says so. `Remove…` takes `.git/usta` last, and only from a git folder that proves itself and holds nothing Usta did not write; when the deleting breaks off half way the rest stays and a notice names it. A merge through Usta that is under way in the moment of a leave is not looked at: the leave asks `index.lock` and the lock of the points, not the gate of the merge (read, not played).
- One look at a lock still decides in four places, each toward "held", and a lock reads as held for a moment after its holder let go while that holder starts a program: `ade-release` `hold.rs` `is_held` and `pulse.rs` `said_by_the_living`, `ade-host` `lock.rs` `is_taken`, `ade-git` `checkpoint/apart.rs` `clears_what_was_left`. None loses a file.
- The lock of the points to go back to (`ade-git`, `checkpoint/shadow.rs`) has no limit: a holder that hangs keeps a way back going. The step of a call that was refused while files go back says `Not allowed`, without the reason.
- The queue: a follower that ended and was not looked at after its owner left the queue is not counted among the twelve copies, so one task may begin and fail with "No copy of the project was free.", which names nobody; the copies of the person's own chats fill the same pool. The limit of a project, one to four, is for the sessions a person starts, the twelve are for the queue: two counts, on purpose since 0.15.0.
- A message sent into a running turn that Claude Code takes and then loses is not told to the person.
- `@src/lib.rs:42`, a path without a space, is only read as words by Claude Code: it opens the file itself and attaches nothing.
- An update from 0.11 to 0.12, 0.13, 0.14 or 0.15 opens no "What is new" of its own: `news/told.rs` has no piece after 0.11.0. The row in About tells them.
- An empty lane of Home keeps its room; a long line in a narrow lane is cut, its whole text is in the tooltip or for the screen reader. In the smallest window the island of the command takes 60 of the height of the lanes.
- The sheet of a question is as wide as the chat: about 1200 × 300 of even warm at 1440 without the panel. To be shown to the owner. In the light looks the line of the state at the foot of the chat is seen as a faint band over a dark desktop.
- On the morning after a night with a failed step the sentence of Home counts that step and the strip and the capsule do not, on purpose.
- For a moment the window may show an ended session beside the agent it has just started; a change of title, mode or effort older than the stamp of the bridge is lost, now with an answer that puts the window right.
- The first start keeps the strip without its doors (`first_run::the_first_start_keeps_the_strip_alone_over_the_sheet`); which doors belong there is the owner's to pick.
- A commit in `ISO-2022-JP` is shown with its control signs; `ISO-2022-KR`, `ISO-2022-CN` and `HZ-GB-2312` are read as before.
- The tables `session_signs`, `queue_issues` and, since 0.15.0, `issue_told` and the three of the week, `week_opens`, `week_answers` and `week_marks`, were made outside the numbered steps of the schema, by the first write, so that an earlier Usta still opens the file; the schema stays at 22. The next numbered step of the schema must reckon with them: a table may be there already, so that step makes it with `IF NOT EXISTS` too, or leaves it alone. That step also makes real the rewriting of the copy for the way back when an answer of the week is forgotten: today that copy has no such tables.
- The week on this Mac: an answer that leaves by the limit of 52 is deleted from the file but not chased through the log and the way back; a history set aside by beginning anew or by going back keeps every answer, and no forgetting reaches it; a forgetting refused because somebody still reads the log has deleted its rows already, and the words stand in the log until the next forgetting or the end of the host; `Said` guards `Debug` alone, so a line of the host's log that held a serialized ask would carry an answer in clear, and no such line exists today; while a host of an earlier build lives nothing is counted and the card stays away.
- A number typed right after a field left by itself answers the question that waits on Home: the terminal of a sign-in or install step, and the name field of the Files tree. Old, not of the week. The deletion of a talk keeps the newest older copy by its name even when that file is no history, and drops a readable one behind it (`store/copies.rs`, `forget`); read in the code, not reproduced.
- When the sign of a session cannot be written, the person sees a message about a change to a session, an act they did not do. Archiving a session and removing a project leave the rows of their signs; deleting a session takes its row.
- Connections and the feed of MCP calls: a tool of a server of others has a name and a weight and no description; the feed is no virtual list, 80 ms a frame were measured with 2,000 calls; `MCP: 0 connected` stands in quiet ink; the chooser of servers may say one word twice; `-k KEY` shows in the detail of an error; a store that cannot be read says nothing in the feed.
- The sign in the menu bar: after a logout the host may live on without a screen, and the sign then does not come; the words of a session that waits without a card are as old as the last change of the roll; that an answer came from the menu stands in the journal of the host only.
- A theme of one's own with a dimmer text can show soft text brighter than plain text under Increase contrast: `pairs::held_apart` asks only that soft text stands above quiet text. The gallery refuses such a theme, a file added by hand is not checked for it.
- Mistakes of a language server in the editor: an answer older than every kept text, nine changes behind or two in a file over 1 MiB, is laid on the oldest kept one, so its marks can lie beside their letters until the server speaks again; a server that gives no version and is late is laid on the text of now; a file that is not open keeps what was pushed about it and lays it on the text that is opened later; a closed file keeps what was said about it, with up to two earlier texts, until its server ends; when a line was changed at its start and broken behind a marked word between two answers, the whole changed stretch is taken for the place of the mark.
- The comment for an issue: a window whose agents still run in the host of 0.14.0 keeps the time a comment went only until it closes. The window of an update still lists the titles of the pull requests, not the plain points of the release.

**Limits of what Usta can know**

- "Asks you" was held against 29 real talks of this project: 36 of 530 last answers count as a question, none falsely, three of them offer more work or greet. Talks of other projects were not read; whether an offer of more work is to be amber is the owner's to decide.
- After an agent committed and edited the same file again, a commit of that file by the person in their own terminal leaves the word about the tests at the first commit.
- Which of several agents has which task is told only when Claude Code tells it, at their return.
- A subagent that writes to the main agent may be told twice (seen only with made-up events).
- A question that only the terminal shows is known by its shape; one of an unknown shape calls nobody, and a message that is not answered within 6 s is called not taken.
- A cycle of modes with a fifth one (`Bypass`) is not handled; the picker follows what Claude Code reports. Until the first prompt it shows the mode the session was started with.
- In a folder without git a file changed by a shell command is no edit, so the turn ends idle.
- What a person changes while the agent works counts as the agent's; what the agent changes in the first moment after it went on by itself may count as the person's and is left alone.
- Edits from before the marks at the end of a turn existed are said to be nobody's.
- Sessions that an earlier Usta already marked as stopped keep that mark, also those of the update from 0.8.0 itself: the old host ends its agents the old way once more.
- The first point of a large repository may be late; it is marked so.
- The name offered for a commit is made of the messages that are read, so in a very long chat it may name the last task.
- The deeds a return cannot take back are read from the part of the chat in the window.
- Whether Claude Code tells of Escape while the checks of a turn run was never seen live. If it does not, a task of the queue says "the checks did not run" and not that the person stopped it.
- A command an agent left running is named at quitting until its next `Stop`.
- While the transcript of a session cannot be read, a change of its folder or branch is dropped.
- Settings of a company are read from files; profiles of a device management are not.
- Only the agent Usta starts gets the tools of Usta, `claude` typed into a tab does not.
- The sleep of the Mac counts as work in the team, and a team woken after hours has short bars.
- Reduce transparency and Increase contrast of macOS are read when Usta starts and when its window comes to the front: a change made while Usta stays in front is seen at the next activation.
- `Answered, no files changed` over an edit that was undone is weaker than the truth in these cases, which read `Finished, not checked`: after a restart (what git showed is not kept), a new file that is gone while another new one came in the same look, a repository whose log of `HEAD` is off or empty, any stash made anywhere in the repository since git last showed the edit. A look at a folder whose stash is younger than two seconds, or whose index is locked, is not taken as proof, so an edit thrown away in that moment keeps `Finished, not checked` until the next turn. The same words stand while the top of the stash holds a file of the same name and is younger than the session's edit of it, whoever made that stash; only the top is asked, and after `git stash drop` the row keeps `Finished, not checked` until the next turn. `--assume-unchanged` and `--skip-worktree` are not seen. A folder reached through a link is not recognised.
- After a restart a turn of more than 600 events is not read, and its row says `Finished`; until the reading is over, every row says `Finished`.
- `Will collide`: when the change that collides is the person's own, the last session that edited the file is still named. Usta does not know which commit belongs to which session.
- An agent of a team that woke before the history was given to the bridge stands in a team of its own, without a task, for that one wake. The window shows the team of the last eight turns that had a crew. A wake after a real restart was not seen with a real Claude Code.
- A revert in a folder that two sessions share stamps the proof of the session it was asked in; the other one learns of it only when its proof is read again and the file is one of its own. Read, not held by a test.
- Sessions from before 0.12.0, and sessions the queue begins at night with no window open, wear the sign their id gives and may look like a neighbour; more than six living sessions share colours. Two windows that begin sessions at the same instant could give the same colour, the first one kept wins. A colour changes before the person's eyes only if the request to keep it did not arrive: then the next start gives the sign of the id.

**The guard and secrets**

- It reads the words of a command: a script written earlier, a git alias, an archive that is unpacked and run, and files `gh release download` saves without a name are not seen.
- What `ask` does in the mode that skips every permission was not tried.
- A value shorter than 8 characters, encoded or cut into parts is not recognised as a secret; a longer value of a private file is hidden also when it is none.
- An old history may hold text an agent typed on a device before `c4505d9`; deleting the session deletes it. The copy from before the last update keeps a deleted session for up to 30 days.
- Hooks that came in an archive are not asked about: they run at a commit, a push, a merge or a new worktree, as in every program of git.
- An agent and the person's own terminal call git with the settings of the folder.
- An agent that fetches the log of a check itself marks its session, and at night its next command waits.
- Any program of the same person can write `bridge/endpoint`, as it can write every other file of theirs.
- What a tool of an MCP server of others does is read from its name alone (`guard::foreign`), and a list never closes that: verbs nobody listed stay quiet (`list_reorder`, `find_nuke`, `get_generate_token`), a digit on a verb or a glued verb still reads (`get_delete2`, `list_deleteall`), and a read whose noun is also a verb says `May change` (`get_commit`, `list_open_issues`).
- A server named exactly `usta` with a tool named exactly like one of Usta's counts as Usta's own in a session that did not get Usta's server: a plain `Claude Code` tab of the dock, or the person's own terminal. That `--mcp-config` wins over a server of the project is what Claude Code 2.1.358 does and no promise of it; `scripts/person/namesake.sh` asks the real `claude`, by hand.
- The sentence of an agent that names a commit: a password of plain letters beside no word about signing in passes, as it does in a request.
- A `claude` typed into a terminal session right after its `.claude/settings.local.json` was wiped has no guard until Usta looks at the folder again; tabs "Claude Code" in the panel are heard by nobody.
- An agent a Usta before 0.8.0 started has the hooks only from the file. The line that brings them was not tried in fish.

**Merges and worktrees**

- With git older than 2.38 the result of a merge is not known before, and no guard of a merge stands.
- A merge a person begins by hand can be taken for Usta's own and taken back: while Usta brings a commit in and a check of the project runs, a reset and a new merge of the same commit look like its own 100 to 250 ms later. Also after `git checkout -f`, after `git restore --source=HEAD --staged --worktree -- .` while `pre-merge-commit` runs, and without `logs/HEAD`. Nothing of theirs is lost, the merge can be begun again. A first repair was withdrawn: it left a `MERGE_HEAD` of Usta's own git standing over an index with nothing of theirs staged.
- What a person writes in the milliseconds between git's look and its writing, or while a check runs its own `git reset --hard`, is lost as with git in a terminal.
- A check that puts files of the merge back without a reset, or in a project without a log of HEAD, is taken for a disturbance; the files stay.
- A program that works under a lock it has closed (JGit), and git in a container or on another Mac, are not seen. An empty `MERGE_HEAD` is moved aside for 5 s.
- When Usta ends in the 2 ms git stands still, git stays so; `kill -CONT` wakes it.
- A list of 20,000 files to bring into a worktree takes seconds, and the pool is locked meanwhile. A disk without hard links refuses new files by name.
- Worktrees that stand already get the files of "Bring them along" when they are given out again, and a running agent does not know of them until it looks.
- A server that neither reads `PORT` nor says its address is not found in a worktree (`$USTA_PORT` in the command helps); one the agent started itself makes Run take the next block. Cookies on `localhost` do not know ports.
- The branch and the diff of a session are frozen when it ends; an edit of its last moment may be missing.

**The window**

- `⌘V` and a promised file that is dropped are read on the main thread by GPUI: an app that hangs holds the window. A promised file of a real app was never dragged by hand here, nor one that is handed over only during the drag.
- A menu goes at once: the kit draws nothing after it has closed.
- In the tree of commits the lines beyond the fifth share a lane.
- A history that was found broken begins anew from what the window holds: the last 450 to 600 events of a chat aside.
- A report of an agent beyond the last 64 gets its price only in the statistics, one beyond the last 256 a block of its own.
- A picture an agent draws is bounded by counting, not by the system: the worst found inside the limits takes Usta to about 1.1 GB for two seconds, and a render cannot be stopped, so the slowest keeps its thread for 21 s and more while a picture nobody has drawn yet waits. A pattern sized by the shape it fills is refused, also in a picture an earlier Usta kept. A picture with black ink that touches a bright shape is left as written and the agent is told, also where the ink of the page would have read well.
- A width that changes while a full-screen program runs is tidied after it ends, and after Resume the terminal is laid out for 80 columns until Claude Code draws again.
- Option is Meta in a terminal until it is turned off in Settings.
- Runtime reads requests from the visible screen of Run only (`METHOD /path status`).
- A change of `.ade/config.toml` from outside is noticed when the project is opened.

**Devices**

- Never tried live: an iPad, any Xcode but 26.4.1, any iOS but 26.4, any Android but API 35, several real devices of one kind at once, a display of 120 Hz.
- **No real phone was ever on the cable** (Б-87): everything about phones ran against pretended `adb`, `devicectl`, `ioreg`, `xcodebuild` and `flutter`, and since 0.14.0 a pretended helper and `app_process` for the two screens, with answers written from documentation. An Android phone is a video only with the scrcpy of the person, else a row of screenshots, and takes plain Latin text only; the screen of an iPhone is a slow picture for the person alone, which no tool of an agent takes: no touch, no erasing, no permissions and no film.
- The guard of the shell does not see a script file that holds `flutter run` or `gradlew installDebug`, nor an iPhone that is only in the same Wi-Fi. A flavor with an id of its own is a warning, because it cannot be told from the app of another project.
- A host that an earlier Usta started tells nothing about cards: until it is replaced, every change of an agent on a phone is refused.
- The picture and the touch of a simulator use private frameworks of Xcode; when they change, Usta falls back to AXe and then to screenshots.
- A finger may stay down on an emulator Usta did not start, after a SIGKILL. A simulator the person restarted may be shut down at quit. A simulator of a killed Usta goes off at the next start.
- A page in Safari stays below two steps a second. Text size does not enlarge a page in the browser of a phone, and its language cannot be set.
- In `auto` Claude Code holds single presses back for about 3 s, lists of steps not.
- A touch of the person on a text field of an emulator counts as a pen.
- Letters outside ASCII reach Android through the clipboard, which needs the live screen.
- The budget of screenshots stops a careless agent, not a determined one: it opens the runs itself.

**Not measured, not seen**

- **The switch for the closed lid is off and was never proven on a real MacBook** (Б-48, recipe in issue #96). macOS may refuse the request or say yes and do nothing, which Usta cannot see. If the host and its parent are killed in one moment while the lid is held, a closed MacBook stays awake until it is opened and put to sleep, restarted, or Usta starts again. Another program that holds the lid the same way and Usta undo each other. The rest is in `docs/history/PROGRESS-0.13-rest.md`, Work with the lid closed.
- The voice with a live microphone in Russian, Kazakh and English, the question of macOS for it, ⌘D and F4 on a real keyboard (0.13.1, Б-75). What was proven is the recognizer on recorded samples.
- `Ctrl+X Ctrl+S` into a running turn, the price of MCP servers with a plan of one's own, a leave with a live session, the page of GitHub that opens filled in: none was seen with a real, signed-in account. A drawing in answer to "infographic" (Б-91) was asked of a real Claude Code eleven times since 0.15.0, and it drew with Usta's tools each time; not seen is the choice where an artifact tool of its own competes, in a session with the person's own plugins.
- A real iPhone and a real Android phone (Б-87): the picture of both, the question of macOS for the camera, how many pictures a second scrcpy gives, that its server really ends on the phone (0.14.0).
- What the glass window costs at 120 Hz, on a Retina screen and in the work of the GPU, and whether a window that is moved jerks to the eye. On a virtual Mac of GitHub `Tinted` cost the window server 6 to 15 % more (Б-42). The frames by look against 0.6.0 on the Mac of the owner (Б-16).
- A real hang or fall after an update, a host that outlives a real exchange, real `ditto` and `codesign` in the exchange, a leave beside a real Claude Code (Б-38). The note on a full disk is proven since 0.15.0, on an image of 4 MB.
- The sign in a real menu bar (Б-30). A `usta://` link that macOS hands to an installed Usta, open or closed (Б-67). The cards of Connections, the count of tools, the feed of calls and the request for a call against a real MCP server: all ran against a pretended `claude` (Б-95, Б-96, Б-97, Б-98). The comment for an issue on a real GitHub and GitLab (Б-68). The forms `Problem` and `Idea` as GitHub shows them (Б-66). An install from the cask of Homebrew (Б-29). The page of a release with its folds in Russian and Kazakh on the real GitHub: 0.15.0 is the first (Б-74).
- The timed budgets of `tests/perf` for the motion of 0.12.0: they need a release build. The frames of the list while the last turns of 200 sessions are read. A real window with a real second program at the file of the history.
- In a picture: the row with `Stop` over a running hook, the card of several answers, the page of a failed agent with `Ask to start again`. By a person: the menu bar of macOS with "Code" and "Past versions of the file".
- The pictures and films of the README and of `docs/screens/` were taken before the glass window and show the sidebar that is gone.
- Three recipes of `scripts/shots/` still point at places the strip of pills moved and play green: `line-hint` shows the plain chat and no hint, what `line-hint-near` and `film-line-led` show was not looked at. The repair is `move id:line-of-work` in place of a position.
- The workflow `map`, the daily walk of the feature map, has not run on GitHub yet: a workflow with a schedule starts from the default branch only. Nothing starts an agent for a red row of the walk by itself: that is the owner's to decide.
- The real blurred window, with the colours of the sessions and the warm sheet on it, was seen by nobody. That a sign reaches the store from the window is held with the window's own store (`kept_sign::a_sign_that_was_handed_out_is_the_same_after_a_restart`), not through a host.
- The words of 0.12.0 in Kazakh were written by agents and read by no speaker (Б-12): `panel` `not_on_this_mac`, `not_followed_live`; `team` `nobody_starts_again`, `ask_again`, `again_draft`; `git` `commit_stopped_by_hand`, `push_stopped_by_hand`, `commit_still_runs`, `push_still_runs`, `is_stopping`; `taking` `own_commits`, `join`, `both_change`; `fault` `one_only_answered`, `some_only_answered`, `free_worktrees`, `claude_settings_are_a_link`, `usta_writes_through_no_link`; `settings` `glass`, `desktop_through_the_window`, `glass_clear`, `glass_tinted`, `glass_off`, `written_again`, `leaves`, `go`, `written_anew`, `stay_as_they_are`, `line_stays`, `nothing_to_take_out`, `lines_come_again`; `projects` `its_sessions_and_their`, `files_stay`, `settings_come_back`, `settings_go`, `settings_written_anew`, `settings_stay_as_they_are`, `line_stays`; `sidebar` `settings_are_a_link`; `versions` `glass`, `moves_softly`, `several_answers`; `home` `waits`, `waits_for`; the headline of the release. Those of 0.13.0 are named by each branch in the history of that release, and with them `versions` `islands`, `by_voice`, `by_cable` and its headline. Those of 0.14.0 and 0.15.0 likewise, and with them the first points of these releases in `CHANGELOG.kk.md`.

**Tests that failed and whose cause is not known**

- `ade-ui` `changes_road::a_commit_of_another_session_is_not_called_ones_own`: once on CI and once in about 150 runs on this Mac; alone it does not fail.
- `ade-ui` `lent_terminal::the_keyboard_stays_in_the_commit_message_when_a_question_ends`: on Linux only; the wait now says which half was missing.
- `ade-ui` `cached_panel::the_caret_of_the_commit_message_blinks`: 3 of 80 runs under a load of 120 to 240.
- `ade-host --test all` under load: one whole run gave 10 failed of 193 (`guests`, `variants`, waits that ran out), the same tests pass alone.
- `ade-host` `night::a_night_of_eight_tasks_and_every_trouble_ends_with_a_true_morning`: now and then on a busy Linux machine, one time in eight; the proof of the task that left in the middle of its checks does not come.
- Known and left, neither has failed: `ade-ui` `deeds::deeds_07_and_11_a_word_brings_its_import_and_a_symbol_is_found` waits 600 ms of the test's clock, not the answer of the server; `tongue_offers::nothing_is_offered_in_a_comment_or_after_escape` cannot fail at its last line, because it looks right after the keys.
- `ade-git` `left_locks::locks_of_a_git_that_usta_had_to_kill_do_not_stop_the_next_merge`, `left_locks::a_lock_of_a_git_that_lives_is_left_to_it` and `retire::a_program_that_stands_in_the_copy_puts_it_off` pass on Linux in a container since 0.15.0 and stay in `scripts/only-on-the-mac.txt`: taking them out is a step of its own, with a run on a Linux machine of GitHub that shows them. In a Linux container that runs as root `quiet::tests::the_mark_of_the_check_does_not_cover_somebody_who_puts_files_back` fails every time; it passes on GitHub.
- Known and left, with its cause: `ade-git` `meanwhile::a_merge_somebody_begins_meanwhile_stays` fails once in a long while under load. It shows the merge by hand that is taken back (Merges and worktrees) and stays until that is repaired.
- The picture of a variant is taken from whoever answers at its port: when its own server dies in its first moments and another program answers there, the picture is of that program. A hold of `ade-release` lives on in a child between its fork and its start.

### Open questions from design pass 2

- Does Escape close the menu Claude Code shows at a plan limit? At an empty prompt it does no harm (2.1.357); the menu itself was not seen.
- "The connection is back" is one plain connection to `api.anthropic.com:443`: behind a proxy it may prove nothing. Nothing is promised, Continue is always there.
- What a closed lid does to the night has to be tried on a real Mac by its owner: the recipe is in issue #96 (Б-48).

## Where the history is

Every file is in `docs/history/`. A release adds one file and one row; see `docs/history/README.md`.

| What | File |
| - | - |
| Phases: the table of every stage with its commits. Phase 1 to 7 state, with Frame times and memory, Design pass, Living look, The look «Лист», First day, The improvement built inside Usta. Phase 0 checklist. `## Итог`, the report on the first build | `PROGRESS-phases.md` |
| Decisions, 2026-12-19 to 2026-12-24 | `PROGRESS-decisions.md` |
| Live devices with Speed, in short; The agent's cursor; The device board, the view; Less noise, one motion | `PROGRESS-0.2-0.4.md` |
| Foundation: the check and the release, signing, tests, hearing the agents, the history on disk, the journal, worktrees, merges, quitting, colours and words. Also in 0.5.1: files of the editor, the host | `PROGRESS-0.5.md` |
| Seen at a glance: Home, what a request says, looks; 0.6.1 Russian, the update, search, proof; 0.6.2 two chats side by side; 0.6.3 | `PROGRESS-0.6.md` |
| 0.7.0: the host, the queue and the night, pull requests, services and logs of servers, what a project knows, the first minute | `PROGRESS-0.7.md` |
| 0.8.0: the editor, language servers, Vim, merge conflicts, the reason of a line, sessions that will collide, a fork of a conversation, trust in a folder, the repair of a pull request | `PROGRESS-0.8.md` |
| 0.9.0: one pass over all that waits, before and after, pointing, rules. 0.10.0: the phone, variants, agents over ACP, schedules, a database for a worktree. 0.11.0: the line of work, nothing lost at a commit | `PROGRESS-0.9-0.11.md` |
| 0.12.0: the glass window, a colour and a sign for a session, motion, the debts of git, of the window and of the store, the third walk of a stranger, install and update, tests that failed once | `PROGRESS-0.12.md` |
| 0.13.0, the look: Home as islands, the command island, navigation without the sidebar, islands in motion, pills that travel | `PROGRESS-0.13-islands.md` |
| 0.13.0, the rest: the voice, the three batches of issues (phones over a cable, MCP servers, Settings as islands, the settings file letter for letter), the closed lid, taking Usta out of a project, files that go back, the open counter, a cheaper check, the backlog in GitHub Issues. 0.13.1: dictation by one press | `PROGRESS-0.13-rest.md` |
| 0.14.0: the screen of an iPhone, live video of an Android phone, install, update and leaving (Б-38), the night, measurements on a Mac of GitHub (Б-16, Б-41, Б-42), motion, Kazakh labels, names for VoiceOver | `PROGRESS-0.14.md` |
| 0.15.0: MCP servers (the request, the sign in the head, the cards, the feed of calls, a namesake of Usta's own server), links to sessions, a comment for the issue, the page of a release, who returns, the night drawn, the words of a commit, the night as a picture, a leave that holds and `.git/usta` (Б-38), the sign in the menu bar, themes of the community, films, one reason, what the third walk left (Б-41), what the image is made of and Homebrew, the guide for newcomers, the verdict of a review, the journals made short, one command to see Usta and the daily walk of the map (Б-25, Б-26), tests that failed once and five more, a mistake's mark that grew and the answers of a language server, a test of the host that waited for a word that scrolls away; a week on this Mac (Б-72, Б-73), pictures an agent draws (Б-91) | `PROGRESS-0.15.md` |
| The lines this file lost on 2027-01-01 without a section to go with | `PROGRESS-left-2027-01-01.md` |
| The lines `docs/DESIGN.md` lost that day: the values of the colour and the glass tables, three pointers | `DESIGN-left-2027-01-01.md` |
