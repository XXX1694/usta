# Usta, history: 0.7.0, agents outlive the window

Moved out of `docs/PROGRESS.md` on 2027-01-01 as it stood. History: nobody reads this file whole, grep it. Where it says above or below, it speaks of the one file it came from; `docs/PROGRESS.md` → Where the history is names the file of each part. What is open today stands in `docs/PROGRESS.md`.

### 0.7.0: agents outlive the window, what cannot be undone is asked first, the first minute (2026-12-26)

**connections**

- 2026-12-25. **Connections in Settings** (`ade-services/src/mcp/`, `ade-ui/src/connections/`): GitHub, GitLab, Docker, then Linear, Jira, Sentry and Figma, then the servers of the project, then what Usta does not know, as it came. Nothing is asked until "Check" is pressed: `claude mcp list` starts the servers of the project, and that is said beside the button.
- Of an address only the host is shown, of a command only the program: `claude mcp list` prints keys that stand in them.
- Usta writes no token and neither `.mcp.json` nor `~/.claude.json`. "Connect…" and "Sign in…" show the whole command, and it runs in a terminal when the person says so. Sentry asks for the organization and the project first.
- A link to a task of Linear or Jira in New session says whether Claude can open it, and what to press if not; when it can, the agent is asked to read it as data.

**forge-foot**

- The status line of Claude Code names the PR of the branch (`TaskSession::pr`), so its number is known without `gh`. A PR whose branch is another one is let go once it is read.
- `cockpit/forge.rs` tells the keeper where every session stands and hears `BusEvent::Forge`; whoever keeps the followers later (the host of agents) publishes the same event. Everything stands behind `closed::Part::Links`.
- `forge::PrLine::of` turns what is known into one line, one sign and at most one step, in both tongues; `Foot::with` puts it into the foot of Changes after everything that is still to do here.
- Signing in is the person's: `Errand::SignIn` runs `gh auth login` or `glab auth login` in sight and closes when `auth status` is good.

**forge-form**

- `PrStage::Creating` is written to the store before `gh pr create`, so a PR made just before Usta fell is found and not made twice.
- `cockpit/forge/{mod,talk,deeds,drafts,issues}.rs` hold everything of GitHub in the cockpit.

**forge-home**

- `forge::PrMood` turns a PR into a section, a sign and a line; `CockpitState::section_of` asks the agent first and the PR only when the agent rests.
- `Change::PrNeedsYou` comes once for a head commit.

**forge-issues**

- `forge::IssueId::named` reads `12`, `#12` and a link, and only when nothing else is written. `issue_links` keeps the issue of a session.
- The text of an issue is cleaned by `ade_core::given` and says whose words it is. The mark of a session with foreign text (T-03) is another branch; until it is there the form does not promise that Claude asks before every command.
- After a merge the issue is asked about in 10, 60 and 300 seconds.

**forge-list**

- `ade_forge::Lab` is the door of GitLab. Its answers in the tests are written after the documentation, no real GitLab was asked. A server other than gitlab.com is asked only when `glab` is signed in there, and never with a token from the environment.
- `ade-forge/tests/all/live.rs` runs the door of GitHub against a real repository: `USTA_LIVE_REPO`, `USTA_LIVE_RED`, `USTA_LIVE_GREEN`, `USTA_LIVE_ISSUE`, then `cargo test -p ade-forge --test all -- --ignored live::`.
- Jobs of one run are started again with one `--failed`: after the first `--job` GitHub refuses the second.
- In a fork Open PR leads to the page of GitHub, because `gh pr create -R` would open it inside the fork.
- A name somebody else chose (an issue, a check) never goes into the message box as it is: `forge/asks.rs` keeps it in the file or strips it.
- The door `Part::Links` waits for the mark of foreign text (T-03) and for the cleaning of `given/`.

**forge-merge**

- Everything Usta writes to GitHub goes through `ade_forge::Door`: `create`, `merge` (`--match-head-commit`), `run_again`, `delete_branch`, `close_issue`. A merge says `merged` only after GitHub says so.
- `cockpit/forge/deeds.rs` keeps one deed for a session at a time, a refusal with the commit it was about, and the rules of a repository.
- `ade_git::newer_there` lists `HEAD..@{upstream}` after a refused merge.

**forge-read**

- `ade-forge` reads a pull request through the person's own `gh`: what it is, its checks, its review threads, the rules of merging. Three cheap questions with the marks of the last answer come first, the whole reading only when something is new. Types and the one decision "how does this PR stand" live in `ade-core::forge`.
- A check that GitHub calls failed or cancelled is looked into once: no failed step means that GitHub did not run it, and there is nothing to fix in the code.
- `gh` prints advice on stderr when it believes an agent asks (`hint: … gh event listen`). It is cut off before the words are understood.

**forge-sheet**

- `ade_forge::cut` takes the lines around `##[error]` out of a log of a job; without one it looks for lines that name a cause. Keys are veiled by `ade_core::given` before the text is drawn or written.
- The log is read once for a job and kept in memory; a new head of the PR reads anew.
- The sheet stands over the files only on demand (`PR 42 …` over the foot), and leads back with Files.
- Texts of the sheet go through `widgets::plain`, so a window test can read them with `texts(window)`.

**forge-strangers**

- Comments of a pull request that are not mine and an issue somebody else wrote mark the session before the text reaches the agent (`UserReply::HasTextOf`, `TaskSession::strangers`), so every command that is more than reading asks. The log of a check does not: it is the output of my own branch.
- The button of a merged PR goes from Merged straight to the next step: `Panel::is_merging_the_pr` ends with the stand of the word, not with its way back.

**forge-watch**

- `ade_forge::Keeper` follows the pull requests of all sessions in one thread and tells whoever holds it: the window today, the host of agents later. `Rota` under it is the schedule alone: it takes the time as an argument and asks nobody itself.
- Nothing is asked for a session out of sight without a PR. A number comes free from the status line of Claude Code.
- The tables of the forge are one migration. `forge_prs` has the session as its key, not the PR: a PR that is being created has no number yet.

**given**

- 2026-12-25. **What Usta gives to an agent has one way** (`ade-core/src/given.rs`): the log of a check, of a service or of a server, and words of other people. `given::log` takes colours, marks nobody sees, keys and the values of private files out, folds repeated lines ("×12") and keeps the end within 300 lines and 24 KB. `given::letter` does the same for a comment or an issue and also takes HTML comments out, and says that hidden text was there. `given::write` puts it into `given/<session>/` in the data of Usta, readable by the person alone, under a line that says that it is data and no instruction. Paths stay: the agent needs them.
- What an agent reads from such a file is told without its contents, by `Read` and by `cat` alike, so a log does not come back into the history (INT-04).
- The files go after seven days (`given::forget_the_old`) or with their session (`given::forget`).

**guard-commands**

- 2026-12-25. **The guard.** `ade_core::guard::asks` reads a command deeply (wrappers, `sh -c`, `$( )`, heredocs fed to a shell, `find -exec`) and names the deed that needs a person. The bridge answers `PreToolUse` with `ask`, for helpers too and for every tool with a `command`; the wish of the card carries `guard`, so the card is the same everywhere. `wish` and `guard` share one set of rules.
- The deep reader of shell lines moved from `ade-bridge` to `ade-core` (`shell_steps`); it keeps the text of heredocs now.
- Seen live with stand-in hooks, Claude Code 2.1.358, Auto: after our `ask` a `PermissionRequest` comes to the main agent, to Monitor and to a helper in the background. With `-p` it does not come, the call is refused. The waiting hook stands on every tool that may need a question, not on Bash and edits alone: the matcher is "all but the quiet ones".
- Known holes: a script written by an earlier call, an alias other than `k` and `tf`, `echo … | sh`, `python -c`, `make`, an address that stands in a variable (`$URL`).
- 2026-12-25. **The text of others (T-03).** `TaskSession.strangers` names those who wrote and whether the person trusts them. It is set by `PostToolUse` of a server where people write and of `gh issue view` and its kin, or by `UserReply::HasTextOf`, which a screen sends before it puts such text into the field. `UserReply::TrustsTheText` lifts it, and somebody new sets it again. It is kept in the database and counts for helpers.
- While it stands, `PreToolUse` answers `ask` unless `wish::only_looks` or the name of the tool says that the call looks and does nothing else. A tool that Usta does not know asks. The switch in Settings does not turn this off.
- Known holes: pages of `WebSearch` and files of the project are not counted as text of others; a tool of Usta itself passes, except opening a page that is not on this Mac.

**people-first**

- R-02. The words of the first run were in the catalogue already; four sentences follow the specification of Aigerim now. `readiness/patience.rs` holds the counter, the ninety seconds and the way out of a step, `step_words.rs` the sentences.
- "Press Enter to start" stands in the row under the text, not below the box, so nothing jumps while a person types. It is there only in a chat with no entry yet.

**people-hints**

- R-03, `tips.rs`. Which hint is due is worked out from the state of the window (`tips::due`), the first of `Tip::ALL` that is wanted and not over; a place only asks `tips::line(tip, …)`. What is over lives in `settings.json` as `hints`. Two hints closed in a row with the cross end them all.
- Hints are shown only after `tips::begin`, which `app.rs` calls for a real window: no scene, demo, gallery or test shows them by itself.

**people-keys**

- L-14, own keys. `shortcuts::Layout` is the one place that knows which key belongs to which command: the usual keys (`usual_bindings`) and what a person chose (`Prefs::keys`, only the differences, by the name of the action without `usta::`). `shortcuts::bind_keys` puts the bindings of the kit back first and its own after them, so a change needs no restart.
- A chosen key beats a usual one. A command that lost its key to another one is not written into `settings.json`: it has the key again as soon as the other one gives it back, and a new default of a later Usta never takes a key a person has chosen.
- The first binding of an action is what the menu bar and the palette show, the last one is what a tooltip of the kit shows. `Layout::bindings` therefore binds the first key twice.
- A binding with a context (the editor's `ON_THE_PAGE`) is no command of the list: it is bound last and stays as it is.

**people-minute**

- R-04. `ade_core::minute` is the scene, `stage::begin` plays it, `--demo` without `--scene` opens it. A cue with `Move::Rests` waits for the person; the answer and the commit let it go on. `cockpit::Heard` is what a pretended agent hears: a message or a commit.
- A commit before the end of the story is answered with "The agent is still at work" and changes nothing (`Cockpit::holds_commits_of`). The name of the commit is the one Usta proposes for any session, nothing is written into a field.
- While it waits for Start the demo opens only its own New session: no folder, no terminal, no run.
- No git of a pretended session is real: `Cockpit::pretends` takes every `GitAction` of it, so a demo never tells a fault about a folder that is not there.
- The endless feed (`DemoFeed`) is no longer played by the window; the tests of `ade-core` still use it as data.

**people-readme**

- R-05. `README.md`, `README.ru.md` and `README.kk.md` have the same headings, points and links: `ade-words`, `tests/all/readme.rs` holds them together. The tables of keys and crates moved to `docs/KEYS.md` and `docs/CRATES.md`.
- "What leaves your Mac" names every connection Usta opens by itself: GitHub at a start and every four hours for a new version, and an empty one to `api.anthropic.com` to see whether Claude can be reached (`ade_bridge::reaches_claude`). Whoever adds another one adds it there, in three languages.
- Four films of the demo, `docs/screens/{night,commit,line,pr}.gif`, 6 to 18 seconds each and under 1.2 MB, stand in the three pages. They were taken by the driver on a Mac of GitHub from the demo itself (`record start … fps=12`, 1440 × 900) and packed with ffmpeg; the quiet wait for the checks is cut from `pr.gif`. Taken again with 0.11.0.
- The live demo stamps its steps with the time they are shown at (`Teller::wake`). Before that a step could begin after the report of its helper, and the helper stood as stopped at the end.
- The Kazakh text waits for a reader whose language it is.

**people-report**

- R-06, `about/report.rs`. What is shown (`Report::whole`) is the string that is copied; no word of it goes into the address of the page. The draft outlives the window until it was copied for GitHub, and never a restart.
- GPUI does not tell whether a browser opened. The address therefore stands under "Copied. Paste it into the new issue." every time.
- `Facts::groups` gives the lines in groups with a stable name; only `versions` cannot be taken out. A test holds that nothing planted (paths, names, keys, words of an error) is in them.

**server-logs**

- 2026-12-25. **Logs of servers** (`ade-services/src/{pipe,groups}.rs`, `ade-ui/src/sources.rs`, `panel/services/{far,errors,add}.rs`). A source is a name and a command a person wrote in the settings of the project or under Services; it is kept beside the window (`log-sources/<project>.toml`, only for the owner), not in the repository and not in the database. It starts only by a press.
- The command runs in a tab of the terminal, so a password is asked there. What it prints also goes through a named pipe to Usta: whole lines, whatever the width of the tab, nothing on the disk. Whoever stops listening ends the command, so a closed window keeps no connection.
- Errors stand in groups: the first line without its time, numbers, addresses, quoted words and keys; the count, the last time and one example. "Give to Claude" gives the example and the count.

**servers**

- 2026-12-25. **Servers of `~/.ssh/config`** (`ade-services/src/ssh.rs`, `cockpit/ssh.rs`, `panel/new_tab.rs`). Usta reads the file itself and never starts `ssh` for the list: `ssh -G` runs what stands in `Match exec`. `Include` with patterns, `~`, `${NAME}`, relative places and 16 levels; the first value that fits wins; a `Match` that cannot be decided is never run and says "may change by conditions". `IdentityFile`, `ProxyCommand` and the rest are neither shown nor kept.
- They stand under the plus of the terminal (eight, then "All servers…") and in the palette, by name or by the word ssh. A tab runs `ssh -- 'name'`; the person types the password. When it ends the tab says "Connection closed" and "Connect again".

**services-act**

- 2026-12-25. **Services in Preview** (`ade-ui/src/panel/services/`, `cockpit/services.rs`). They are the last word of the second row of Preview, only when the project has a compose file, and never choose themselves. Docker is asked while they are in view and only then: a hidden view holds no program. The order of the rows stands while the pointer is over them.
- **The log** opens under the row, follows its end until somebody scrolls, and shows "Errors" alone on demand. A line, a drag or ⇧ and a press choose lines.
- **Acts** run in a terminal tab "Services" of the open session, always from the main folder of the project. Start asks first: the names of the services and, in bold, what is dangerous in the file (the socket of Docker, full rights, a folder outside the project, the network of the Mac, a `provider` that runs a program here). What was allowed is a print of the whole resolved file, so `include`, `extends` and `env_file` ask again too; a comment does not. Stop and Restart need no approval, and ask when another session works.
- Before Start the ports of the service and of all it depends on are compared with Docker and `lsof`; who holds one is named and nothing runs.
- Docker is asked with the environment of the person's own terminal, the one the command runs in: a `DOCKER_CONTEXT` or a variable of the file from `.zshrc` counts for both. For an act it is read anew; without an answer of the shell nothing starts.
- A project of the same name in another folder is never touched: Compose would replace its containers. Usta names the folder instead.
- A start that makes a running service anew asks when another session works. Nothing far is fetched while a file is read (`COMPOSE_EXPERIMENTAL_GIT_REMOTE`, `…_OCI_REMOTE` are off).
- `down`, `rm`, volumes and images have no button.

**services-give**

- 2026-12-25. **The log of a service goes to the agent with one press** (`panel/services/give.rs`): the last 300 lines, or the ones that are chosen, without keys and without the values of `.env` and of the compose file, as a file on the shelf and one sentence in the message box. What the person wrote stays above it; the same log a second time only gives the keyboard back. Nothing is sent. The button is the one solid block until something is written, then Send is.
- Pictures without Docker: `USTA_STAGE_SERVICES=well|fell|off|taken|asks` beside a driven demo puts pretended services into Preview (`stage/services.rs`).

**services-read**

- 2026-12-25. **The services of a project are read, not driven.** The new crate `ade-services` asks `docker ps` once with a form of its own (labels one by one, because the joined ones break on a comma), `docker compose config --services` for names that have no container yet, and `lsof` for a port that no container holds. `docker inspect` and `docker compose config` without a flag are never called: they print passwords. Health, the exit code and the ports come from the same `docker ps`, so there is no second call for them. A container belongs to the project when its folder is the project or one of its worktrees; a worktree whose file names its project shares the services with the main folder.
- Exit codes 130 and 143 count as stopped: somebody asked the program to end. 137 stays a failure, because it may be the memory.
- `Watch` lives as long as somebody holds it: one reading for all events within 300 ms, every 10 s when `docker events` is silent, every 5 s until Docker runs. Healthcheck events are filtered out by Docker itself.
- `Log` keeps 5,000 lines and 4 MB, tells of news ten times a second at most and counts the lines nobody saw. A fault is known by its level, its name or a status 5xx; the lines of its trace belong to it.

**sight-look**

- `USTA_MOTION=whole|reduced` tells a driven debug build how to move: the Macs of GitHub reduce motion, so a film of a motion showed one jump. `scripts/shots.sh` asks for whole motion in every script named `film-*`, and for reduced in the stills.
- A script with the line `# points` keeps the pointer where it left it.
- The scenes of the demo carry the proof of a session at rest (`BusEvent::Proof`), made from its own events as the bridge makes it.
- The panel's window over a restart is held by a test: its place, its size and the session it was left with.

**bar**

- `ade-ui/src/bar/`: `facts` reads the cockpit, `told` turns facts into cells (a pure function, a test for each cell in both languages), `fit` lets cells leave by `Turn`, `rooms` moves their widths, `face` draws, `acts` and `keys` answer, `pop` holds the three popovers.
- The bar is a view of its own and is kept (`kept::still`): it compares the words of its cells, not its facts, and redraws only when a word changed (`bar::the_bar_is_drawn_only_when_its_own_fact_changes`). At rest it asks for no frame (`bar::a_bar_at_rest_asks_for_no_frame`).
- Edits are counted once a second at most, the figures would never stand still while an agent writes.
- Services are told only while somebody watches them. The view of the services now goes on watching when its tab is left, as long as a chat of the same project is open and the bar is there; on Home it stops. Before Services were opened once in a project the bar says nothing of them: it starts no Docker by itself.
- "No connection to Claude" comes from a session that is open and offline (`Cockpit::is_offline`), it goes with the notice of that session.
- The entry for the editor is `Bar::reads(Some(Reading { server, errors, first_error, place }))`; clicks come back as `bar::Asks::{NextError, GoToLine}`. No cell is shown until somebody calls it.
- `USTA_STAGE_BAR=ahead,passed/failed/newer` puts the states on the stage of the demo for pictures, a slash waits four seconds.

**candy-changes**

- `GitView::made` holds the commits that are not there yet (`ade_git::commits_made`): read only while nothing is uncommitted, six at most.
- `panel/changes/road/` says which stops there are and where one stands (`Road::of`), out of what `next.rs` already counted. `passing.rs` remembers what was shown a moment ago, so a change moves and another session does not. `parting.rs` holds the old diff until the button says Committed, then lets its files go down into the foot.

- The foot of Changes says neither how many files changed nor the branch, and the tab has no number: the bar at the bottom of the window does (`super/bar`). Side by side went into the dots of the foot.
- The demo has a scene `road`: commit, push, open the PR and merge it, everything pretended (`stage/road.rs`). The commit of the demo comes into its tree.
- The head of the sheet of a PR and its road said Merged half a second before the button did. Now all three say it at once (`is_on_its_way_to_main`).
- Merged stood whole for 0.38 s, measured on the film. The 0.6 s now begin when the new ending is there.
- The words under the heading of the sheet of a PR dropped by 6 pt when it became Merged, because that heading is larger. It has one height now (`road::HEADING_OF_A_PR`).
- The scene `road` (`--demo road`, for the camera only) told of a lost project folder where the tree of commits stands. It tells the made-up tree now, and the merge lands in it.

**candy-chat**

- `flight.rs`: a text that goes from one window to another. `flight::begins(words, from, cx)` notes where it stands, whoever draws the same words within `OPENS` wraps them in `flight::flying`, which paints them above the dialogs.
- `session/queue/given.rs`: the first message of a chat before Claude Code has told it (`Given`). It is drawn by `prompt::prompt`, so the entry of the feed takes its place without a move (`Arrivals::stood`).
- `Hold::least_height` adds `pushes_by`: the last entry takes the room it will need along the spring, so the text above moves with it and not only once the free room is used up.
- `edge::Top` remembers which line the top edge cuts; a line that was whole a frame ago is covered over `WORDS_GO`.
- `motion::opened` and `left` end exactly at 1, there is no last step of a pixel.
- Scene `chat-sent`: a session whose Claude Code is still starting, with its first task. `next` lets it start.
- `Leaf::row` has no margin any more, `page::sheet` holds a page of the person at `leaf::LINE` 720, `page::running_head` says its name in the head once the title is scrolled away.

**candy-home**

- `home/held.rs` knows how the asked block came (`Turn`): it opens, it takes the place of the answered one from the height of its own row (`Rooms::lets_go` hands the room over), or it swaps with one the person chose. The answered one is drawn by `home/passing.rs` for the 430 ms it folds, without ids and without focus.
- `Rooms` (`sidebar/room.rs`, `sidebar/stay.rs`) can grow a line that turns into another kind (`Placed::is_another_kind`), so a row that becomes a told request does not jump.
- `home/night/` is the ladder: `mod.rs` which tasks of the queue belong to the absence, `scale.rs` the scale and the limits in it, `rung.rs` and `bars.rs` a row, `top.rs` the hours. It needs two tasks with runs, else the rows of before stand. `Morning::stretches` (`ade-core`) brings the runs of a task to the window; a host of before does not send them and gets the rows of before.
- `home/entrance.rs` lets Home enter once: when Usta opens, and with its news after an absence. 600 ms in all.
- `team/score/` is the team over the whole window (`Cockpit::team_is_whole`, the same flag that makes the terminal whole). `team/film.rs` holds the past while the line is pulled. Time and Replay of the Team tab are gone with their code, the tab is a tree.
- `R/en/black/film-1-answer` of 2026-12-26 was made with Reduce motion: the branch of that shoot had no `USTA_MOTION=whole`. It does not show how Home moved.

**forge-window**

- The strip of running checks (`panel/changes/sheet/strip.rs`): a segment fills when its check ends, stands for 500 ms when all have passed and folds. It is still when the agent works and when motion is reduced.
- `live_pr` walks the whole way of a PR in a headless window against a real repository. It is ignored and wants `USTA_LIVE_CLONE`; `.github/workflows/live.yml` of a branch `live/forge-window` builds the program for it.
- A commit and a push in one command are a push (`cockpit/forge/told.rs`).
- `Part::Links` is open in a release. Closing it again is one line in `closed::Part::is_open`.
- In a log only the line that names the failed test is red, what was expected and what came is bright, the rest is quiet (`sheet/log.rs`). The code of the program is red only when the log says nothing more.
- The head of the chat shows the sign of the row in the list when the session has a PR.

**home-still**

- Home is a view of its own (`home::Home`). A row of a session is a view too (`home/row.rs`), and everything it shows is one list, `home/shown.rs::Shown`: the row reads nothing else of the cockpit. The list is made at every draw of Home and compared with the one the row was drawn from. The same list: the row is replayed from the last frame. Another list: the row is drawn in this very frame, not in the next one.
- Fear of a row that stands still is held by `home::tests::still` and `still_session`. A table of twenty facts changes each of them (step, figures, question, name, time, order, pull request, theme, accent, tongue, size of the text, density, pointer, keyboard, width …) and asks that the row was drawn and that the window equals a full redraw, element by element and fill by fill. A field of `Shown` that no fact of the table changes fails the test, and so does a field of `TaskSession` nobody named.
- Measured in instructions of a frame (callgrind on Linux, 90 frames pass before the count, the same program twice differs by 0.2 %), v0.5.1-beta.28 to f4052e3cd, the black look. Home, 48 sessions in 12 projects: an update of one session 85.2 to 75.5 million, the same after 2,000 events a session 86.7 to 88.5, a draw where nothing changed 8.4 to 5.1. Home at rest with two sessions: 5.4 to 4.4 without an agent at work, 7.4 to 6.4 with one. The chat, 6,000 events: an event a frame 31.9 to 30.5, a scroll 31.1 to 28.2, a redraw 30.9 to 29.4.
- The words of a session's line are made once for the sidebar and Home (`signal/known.rs`): until the cockpit is told something, for a second at most, in one tongue.
- The menu of a project in the sidebar is built for the row under the pointer or the keyboard and for a screen reader; the others keep its room. Twelve projects had cost an eighth of a frame.
- The card of a hovered row reads the session when it opens, so a resting row never shows an old one.
- GPUI keeps no accessibility nodes of a view it replays, so a screen reader lost the sidebar and the chat whenever they rested. While one is there, nothing rests (`kept.rs`), held by `cached_columns::a_screen_reader_hears_the_columns_that_rest` and `still::a_screen_reader_hears_a_row_that_rests`.
- The windows of the tests bind ⌘A, ⌘C, ⌘X, ⌘V and ⌘Z in a field on Linux too (`support/fields.rs`): seven tests left the list of what needs a Mac.

**hooks-stay**

- 2026-12-26. **Hooks stay on in every session Usta starts.** `disableAllHooks: true` in the settings of a repository or of the person silently took away the cards, the guard, the mark of foreign text and the checks. Every `claude` that Usta starts is now given `disableAllHooks: false` through `--settings`, which stands above the settings of the project and of the person, also when the project has a status line of its own (`HOOKS_STAY`) and in the queue (`Kit::for_the_queue`). Only the settings of an organisation stand higher.

**host-bundle**

- 2026-12-25. **Usta.app carries `usta-host`** in `Contents/MacOS`, beside the program that starts it. It is signed first, under the name `usta-host`, with the hardened runtime and without entitlements: a signed host lets only programs of the same team and of the names `dev.usta.app` and `usta-host` speak to it. `image.sh` asks the host in the finished image for its version. Notarization goes with the app.

**host-firm**

- 2026-12-25. **The host behind its door, made firm** (`USTA_HOST`, review of the train). A host that holds the lock is found whatever the door says: two would write one history. When it does not let a window in after three tries, the history says so, with a button that ends it and starts another (`ade-host/src/link/away.rs`, `Link::starts_over`). A window at a host never changes the schema (`Store::open_at_a_host`); an earlier host nobody works at is ended and started anew, one with agents keeps them and the history says why it waits (`link/earlier.rs`).
- "Stop all and quit" believes only a host that says `Leaving`. Otherwise `usta-host stop` is sent and outlives the window (`start.rs`, `sends_who_stops_it`).
- An end no window was told of is kept (up to 1,024), and an agent that is still being opened when the person leaves the others working goes on as well.
- Nothing changes for the person: the door is closed.

**host-parent**

- 2026-12-25. **The host has a parent (piece 8a of the night queue).** `usta-host run` with a history starts `usta-host work` with the same words and waits. A host that falls is raised after 1, 5 and 15 seconds, at most three times in a row; ten minutes of life start the count anew. Its agents are gone with their terminals, the queue goes on as after any fall. A host that leaves in order is not raised, and one that never stood up ends its parent at once, so a window sees the failure immediately.
- `usta-host stop` ends a host that does not answer together with its parent, a signal to the parent is passed on. The lock, the socket and the number in `host.lock` belong to the host itself, the parent holds nothing. A host without a history (terminals only) has no parent.

**host-ports**

- 2026-12-25. **Whoever keeps the history lends the ports of the worktrees.** `ade_git::Ports` says who remembers them: without the host it is the store itself; with the host the window reads the store and asks the host to write (`StoreAsk::LendPort`, `FreePort`), and reads again to see whether the block became its own. Before this the window was a second writer of the history while the host was there.

**host-queue**

- 2026-12-25. **The queue's model (piece 1 of the Night).** Nothing calls it yet. `ade_core::queue` has the task, its eleven steps, the reasons, the requests of a window (`QueueAsk`), the rules (two at once, a reserve of 20 %) and what was seen of the plan. `QueuedTask::meets(news)` is the whole table of moves without any I/O: it answers with the changed task, what has to be sent to the agent (`task`, `mend`, `reset`) and whether everybody pauses, or refuses.
- Every send has a key (`task:<id>`, `mend:<id>`, `reset:<id>:<stop>`). A test throws 3,000 random nights at a task: no key comes twice, there is at most one continuation after a failure, an end is an end. The store never takes a send back from `heard`.
- One migration makes the tables of the queue: `queue_tasks`, `queue_runs`, `queue_sends`, `queue_state`, `plan_seen`. The ports of the worktrees (piece 5) come with a migration of their own. A step, its run and its send are written in one transaction, before anything is done outside. The recorder does not write queue events, only the host does, through `Store::keep_queued`.
- Decided here, the contract is silent: signing in again in the middle of a turn is a question to the person (`asked`, `sign_in`) and pauses the queue; no payment ends the task and pauses the queue; seven stops (limit or reserve) end the task as `limit_again`; a deleted session takes its finished task along, a removed project all of its tasks; "put again" keeps the old id in `again_of`.
- The migration is number 13, after the two of `super/sight-data`.

**ideas-schedule**

- **Schedules live in the host** (`ade-core/src/queue/routine.rs` the rule without any I/O, `ade-host/src/queue/routines.rs` its keeper). `Routine::since` is the moment up to which everything is dealt with; what is due is counted from it in the zone of the Mac, nothing else is kept. The rule and the tasks it called are written in one transaction, so a fall in between neither loses a run nor doubles it. A test sleeps through a year at random for all nine choices of days: every hour is either run or told, never both.
- A run that is up to an hour late begins (the lid was opened at 09:20), later it is told as missed. Whether the Mac slept or Usta was closed is not known, so the words name both.
- `QueuedTask::call` names the schedule and the hour a task came from. Missed hours of one schedule are one line until somebody sees it.
- A finished run marks the older, unseen runs of its schedule as seen, but only those that were skipped or changed no file and asked nothing: one finding in the morning, the freshest. Runs with changes stay.
- A schedule is kept for long, so it holds no key: the host refuses a text with a known key or with a value of the project's private files.
- While a schedule is on, the host stays after Usta is quit, also when nobody works, and nothing is asked about it; idle agents end as they did. The Mac is kept awake for its hour as for a task with an hour: on the mains, from six hours before. After a restart of the Mac nobody starts the host before the window is opened.
- Claude Code has `/loop` and `CronCreate`: they live in one session and only while it is open. Claude Desktop has schedules, without the queue, the reserve and the checks.
- N-13: `docs/VISION.md` names the schedule, `ways.rs` holds the words and that a schedule says nothing once it is off.
- Migration: `queue_routines`, two columns in `queue_tasks`.
- The door is `closed::Part::Schedule`.

**knows-clashes**

- `knowledge::clashes` finds nine kinds of quarrels between the rules of a project without a model. Only what loads together is compared. The rules that guess are tried on twenty public repositories, listed with their commits in `crates/ade-project/tests/corpus/files.txt`: push a branch `corpus/<name>` and GitHub fetches them (`scripts/corpus.sh`) and prints every finding. A finding nobody has judged in `judged.txt` fails the run, and so does a rule that is wrong once in five.
- Words that keep a rule quiet stand at the top of its file under `clash/`. A new false finding is answered there, not by a softer message.
- `ade-project` is built with `opt-level = 2` in the dev profile, like `ade-draw`: a hundred files of rules are compared in 26 ms on Linux instead of 240.

**knows-decisions**

- A decision is a file in `.ade/decisions` of the project (`ade_project::decide`), with the session and the event it came from. A bookmark beside an answer of the agent and the command "Save as a decision…" open the form; the palette finds decisions by their words, Knowledge lists them and leads to the place in the chat.
- A decision made in a worktree is saved there and comes with the merge. `Cockpit::look_at_decisions` reads the project and the folders of its sessions.

**knows-ollama**

- `ade-small` calls a model of Ollama on this Mac for three small jobs: the title of a new session, the draft of a commit, the summary of a finished turn. Off by default, and while it is off no connection is made. Only a loopback address is ever called, no redirect is followed, a model that goes to a cloud is not offered.
- A title of the local model gives way to the person and to Claude. A draft is the placeholder of the message field, so typed words always win. A summary says "local model" and is never evidence.
- One job at a time, three wait, the oldest gives way. No answer in time, a refusal or nonsense leaves everything as it was.
- The demo has an invented project on the disk (`demo_ground.rs`, one folder `usta-demo` in the temporary folder), read by the same code as a real one. Pictures: `scripts/shots/knowledge*.txt`.

**knows-screen**

- The tab "Agents and skills" of a project is "Knowledge": what a session begins with and its weight, rules that quarrel, the memory of Claude Code, skills, agents, servers and hooks. It has no door any more, the old tab is gone.
- `Looked` (`cockpit/knowledge.rs`) is read in the background when the tab opens, when the setup of the project changes, after a session with a conversation begins and after every save. The view draws `knowledge::lines`, a plain list that tests read without a window.
- The home of the person comes from `Launch::person`. With `--data <file>` it is the folder `person` beside that file, in a demo there is none, so no run of an agent reads the real `~/.claude`.
- A file is saved through `ade-files`: a change from outside is never written over without a yes. A note of the memory goes to the Trash (`trash.rs`), first its line in `MEMORY.md`, then the file.

**knows-sources**

- `ade_project::knowledge` says what a session of a project begins with: rules, imports, memory index, skills, agents, servers, hooks and what Usta adds, each with its owner, its weight in tokens and why it is not loaded. It reads files only; the list of files of the project comes from outside (`tree`).
- A weight is `Cyrillic / 2.2 + the rest / 2.8`, an estimate. The whole comes from the first answer in the transcript (`ade_bridge::first_request`).
- The hook `InstructionsLoaded` is heard now. The bridge keeps what it names in `<data>/loaded/<session>.jsonl` (100 sessions at most), wakes no session with it and writes no row.

**lanes-parent**

- Up to 48 lanes a line has a lane of its own. All lines over that had lane 48 together, so a line that ended there ended every other one that passed: in the history of Usta itself (51 lines at once) the merge `54806a32` led to `22af2ed5` instead of `99c81252`. Now each line of the crowd has a number of its own above 48 for its ends. Between them the crowd is still told by one line in lane 48, so a row never costs more than 49 passing lines however many branches there are.
- The window looks as it did: the sidebar is 360 px at most, there it draws everything from about the seventeenth lane on as one thick line, and `History::width()` stays 49 at most. What was wrong was the answer of `ade-git`.
- Held by `a_line_without_a_lane_of_its_own_ends_at_its_own_commit` and by twelve random histories of 400 commits and up to 90 branches, compared with git (`histories_with_more_lines_than_lanes_are_what_git_tells`). The first 400 commits of a long wide history are held too (`the_first_part_of_a_wide_history_ends_its_lines_where_git_does`).
- As fast as before, both ways in one run on Linux, the middle of 21 (debug build): 189 and 183 ms for 50,000 commits in 14 lanes, 329 and 327 ms for 20,000 commits of 90 branches, 299 and 301 ms for 20,000 commits of 3,000 branches.

**links-firm**

- Every order of compose that Usta types runs with the remote includes switched off (`docker::told_to_stay_near`), Stop, Restart and Shell too.
- `gh pr view` and `glab mr view` without `--json` bring text of others; `--author @me` frees a command only while it asks for no comments and no reviews. The names in `gh pr list` and `gh issue list` still bring no mark.
- What was said on the bus before the typing goes to the host before the typing (`Holder::says_in_turn`), so a mark is not late after a lost connection.
- `git checkout` with one word leaves the branch even when the word has a dot; `git checkout a.rs && git push -f` asks now, `git checkout -- a.rs` does not.
- `no-new-privileges` is a protection and not a danger; the rights and the network of a build are named; an old Compose that does not tell the env files is said to be unchecked.
- `dotenvx`, `mise` and `railway run` are read through; a migration by the name of an MCP tool asks; Docker on `tcp://localhost` and Rancher Desktop are this Mac.
- Text of others is a change of the session (`SessionChange::Reads`) and not only a word to the bridge, so a session from long ago keeps its mark until its agent starts. The log of a check marks the session when the PR comes from a fork.
- A panel that is held by one session starts logs and opens servers for that session, not for the open chat.
- The window of the panel follows its services when it opens. A list of logs that could not be read is not written over; the panel says why.

**night-awake**

- 2026-12-25. **The host keeps the Mac awake** (`ade-host/src/awake.rs`, `awake/door.rs`). An IOKit assertion `PreventUserIdleSystemSleep` named "Usta: agents at work": the screen goes dark as usual, and macOS forgets it with the process, however it ends.
  - It stands while a session works and for 60 s after the last one. It is made for 15 minutes and anew every 5, so a host that hangs does not hold the Mac for ever.
  - The power is asked once a minute. Under 20 % without a cable the Mac may sleep, from 25 % or with a cable it is kept again.
  - `Awake::stands` tells the queue what the power is and whether it is low; `Need::OnlyWhenPlugged` is for a queue that waits for a limit. Nothing asks for either yet.
- The window says it in two places: the question at leaving, when an agent is in the middle of a turn, and the hint at Working on Home. A command an agent left running keeps nothing awake, so nothing is promised about it.
- The functions of IOKit are declared by hand beside `core-foundation`, which the host has already: six of them, and no new crate.

**night-back**

- 2026-12-25. **Go back to here** (`cockpit/back.rs`, `session/back/`). The points were kept before each message since long, now the window knows them.
  - The hour beside a message turns into the sign of the return under the pointer. Without a point its hint says why: no git, or no longer kept. In the palette "go back" lists the messages of the chat that have a point.
  - A message and its point belong together by their time, 15 s apart at most. Nothing about it is written into the store.
  - The window lists what comes back, goes away and returns, what the person changed, and what stays with the reason, each file with its lines. Under it stands what never comes back, and what the agent did since then that is of this kind: commits, pushes, packages, containers, a database, a server.
  - "Go back, keep mine" leaves the files of the person. "Go back with mine too" keeps their text in the point before the return, and Undo brings it back.
  - The files are compared once more at the press. When they changed meanwhile, the new list stands in the window and nothing goes back. The bridge looks a last time before it writes.
  - After the return a line over the message field says so until the next message, with Undo. Undo leaves alone what was written after the return. Files that did not come back are named with the reason and can be tried again.
  - The feed keeps a row "Went back to 14:41". Pressed, it leads to the files as they were before that return, as long as the point is kept.
  - A message with a point is a stop of the feed: the arrows come to it and show its sign, Tab goes to the sign, Enter opens the window.

**night-list**

- 2026-12-25. **The queue of the night has a screen** (behind `USTA_HOST`, `closed::Part::Host`). What the window knows of it is `Cockpit::state().queue()`, what it wants goes through `Cockpit::tells_the_queue`.
  - `ade-ui/src/queue/`: the words of every step and reason (`words.rs`), the one line under the title, the most important first (`head.rs`), with the bar of the plan and the button that belongs to it.
  - Home has a section Queue between Working and Ready (`home/queue.rs`): tasks that wait, are being prepared or wait for a limit. A task whose agent works is told once, as its session. Eight at once, the rest behind "more".
  - A task is moved with ⌥↑ and ⌥↓, taken out with ⌫ (ten seconds to take it back), changed with Enter.
  - `new_task/`: the form. Enter adds the task, empties the field and keeps the choices, so five tasks need no mouse. ⌘⇧N, "Add a task" on Home, the palette and the menu Session open it.

**night-open**

- 2026-12-25. **The door of the night is open.** `closed::Part::Host` is gone. `USTA_HOST=0` closes it again for one run: agents live in the window as before. To close it for everybody, revert this one commit.
- An agent that fell in the middle of a turn never went on: its session still looked at work, so nothing was typed. Now the host says that the turn is over before it starts the agent again (`Drive::comes_to_rest`), and the engine believes a rest that is newer than its own (`engine/learn.rs`). Claude Code sends no `Stop` after a hook answered `continue: false`: seen live, 2.1.358, twice.
- The words of the pause decide whether the work goes on. With "Do nothing more now" the agent ended its turn after `continue` without doing anything; now the words say that the next message ends the pause (`queue/line.rs`). One live run each, Haiku, the hook was a stand-in.
- An agent that ended while its text was being typed was started twice or not at all. The end now waits for the answer of the delivery (`Live::ended`), and the delivery does not wait for an agent that is gone.
- A host that leaves lets its queue rest before it ends the agents: their end is no fall of theirs. A task that was begun goes on with its conversation and never begins anew (`Rise::GoesOn`).
- A text with a key is heard although its echo hides the key, and a finished task forgets the key.
- A project without a commit is worked on in its own folder: there is nothing to make a worktree from.
- The price of a task is the sum of its runs; Claude Code counts from zero after `--resume`, seen live.
- `git add -f .env` and a commit in another folder of the same command are asked about (`secret_guard.rs`).
- The night after two reviews (`ade-host/tests/all/pauses.rs`): the pretended agent now sends `StopFailure` as Claude Code does, and the clock of a test goes ahead (`time::goes_ahead_for_all`) instead of being waited for. A session is brought to rest before `continue`; silence counts from the moment the work went on; a network and a server cost the one continuation, not the task; a task is not over while its command runs, for 30 minutes at most.
- "Stop all" pauses the queue (`QueueDo::WaitForThePerson`), a restart does not. Who was at work is put aside (`QueueNews::IsPutAside`), and that is no fall.
- What Usta may type by itself is a type, `OwnWords`: a task, `continue`, a message the person put ahead. `ways.rs` holds the list.
- A resumed conversation counts its price from nothing, so `spending.rs` is told when a run began (`TaskSession::counts_from`).
- Whether Claude Code honours a hook timeout of twelve hours was not seen live. If it does not, the menu stays in the terminal without an end.
- Trust follows the git root, and only a person gives it. `cockpit/unopened.rs` reads it in the background (`ade_bridge::greeting`) when the form opens, a task comes, the window is back or an agent stops greeting. The text of the form waits in `Unopened::draft` while Claude is opened.
- `tests/all/live_night.rs` sleeps: it runs the real Claude Code over a folder a person trusts (`USTA_LIVE_GROUND`, `USTA_LIVE_HOST`) and stops at the question of trust.

**night-secrets**

- 2026-12-25. **`.env` stays out of commits, notices and reports.**
  - A commit from the window with nothing staged takes every file it shows except the private ones, and names them: "The 1 file you see. .env looks private and stays out". A file staged by hand goes in and is named too. The removal of a private file hides nothing and goes along.
  - `secret_guard.rs`: before an agent runs `git add` or `git commit`, the bridge looks whether a private file would go in, and answers the hook with `ask`. Claude Code then asks the person. A file git ignores is nobody's concern.
  - The report somebody copies about a git fault no longer holds the values of the project's private files, whatever they look like. They are read at the moment of the copy and kept nowhere.
  - Tests with a mark in `.env`: the store and its `-wal`, the search, the notices, the copied report, the points (not in the objects of the project, not in a mirror push), a worktree with a loose `.env` is not taken again.

**queue-awake**

- 2026-12-25. **The queue knows a low battery and says when it needs the Mac awake.** With a low battery nothing new begins and nothing goes on after a limit, the reason is `Battery`; who works is left alone. `need_of` (`ade-host/src/queue/need.rs`): a task that is prepared, started, worked on or checked needs the Mac awake; a reset or a set hour within 6 hours needs it only on the mains; a question, a pause and a far reset do not.
- Decided: a task "at 02:00" is waited for like a reset, though the contract names only the reset. Without it an idle Mac would sleep past the hour. To take it back: the `TaskAfter::Time` line in `begins_at`.
- `who_needs_more` joins what the queue needs with the agents at work, one `awake.rs` keeps the Mac for both and tells the queue about the battery. After a sleep past the hour the task begins on waking, within the 4 hours of the contract.
- A Mac with less than 20% and no mains begins no task, so the tests of the queue need the mains too.

**queue-ground**

- 2026-12-25. **Ground for the queue in the host.** Every write into a terminal says why (`ade_terminal::Why`): the person, an answer of the terminal itself, or one of the five words Usta may begin a turn with; these five are noted down with their size, never with their text. Reading the screen of Claude Code (`reading.rs`) moved from the window to `ade-terminal`, so the host sees a menu as well. The bridge can be given the checks of one task (`OwnChecks`) and asked whether a message stands in the transcript (`was_told`). What a tab was started from (`About`) is described in `ade-host`, for both sides.
- Nothing of it is seen in the window.

**queue-limits**

- 2026-12-25. **The queue keeps the reserve and stops what goes nowhere (piece 10).** `Halts` of the bridge says "stop" to one agent at its next tool (`continue: false` with a refusal), the turn counts as over when it rests or after 3 s of silence. The driver uses it when a window of the plan comes to the reserve, and when an agent goes round in circles for the second time (the same command failing six times, or a change made and taken back). 30 minutes without a sign and without a tool at work stop a task as well.
- After a reset one task goes first, the others after its first number: a number from before the reset is no number any more. A limit that comes again is not tried sooner than after 15 minutes.
- Agents of the queue are started with `autoContinueAtUsageLimit: false`, so only Usta goes on after a limit; before "continue" the menu of the limit is closed with Esc, only if a menu is shown.
- Not checked with a real `claude`: whether `Stop` comes after `continue: false`, and what the menu of a real limit looks like.

**queue-morning**

- 2026-12-25. **The morning of a task (piece 13).** When a task is over the host puts together what happened without a model: `Morning` in `ade-core/src/queue/morning.rs` holds the outcome, the joined proof (`Proof::joined`: the last word of every check, a later change ages it), what needs a look (no checks chosen, checks that did not run, a private file, a question at the end, a fall, a shared folder) and the cost (time and dollars of its runs, the plan before and after). "Proven" needs a check that passed and still holds. It is kept in `queue_tasks.morning` and told as `QueueMorning`; a proof that comes later makes it anew, a host that rises catches up.
- Not here: the diff of the task's branch against its base, the screen.

**queue-said**

- 2026-12-25. **Messages that wait in a chat go out without a window (piece 9).** While a window is open it sends them itself, as before. When the last one is gone the host takes over: every 2 s it looks at the messages kept in `unsent`, and types the next one when the agent of that chat rests, shows no menu, has no trouble and is not at a task of the queue. A message is marked as on its way in the same row before a key is pressed, so a window that comes back does not send it again; after a fall of the host the transcript says whether it arrived.
- What the person held back with Stop stays held after a restart too (`Unsent::is_held`).
- A message Claude Code did not take is put into the chat with its text, the ones after it wait for the person.
- Decided: the sender changes with the presence of a window, the queue itself did not move into the driver. One sender at a time either way, and the screen stays as it is. To take it back: remove `says_what_waits` from the driver's round.
- Three tests hold what Usta may say to an agent (N-13), in `ade-host/tests/all/ways.rs`: every place of the host that writes into a terminal is counted by its reason; a stand-in that keeps every byte hears the texts of the tasks, one "continue" after a fall and one after a limit, a message of the chat, and nothing else; with an empty queue, a limit that is over and a fault of the server not a byte comes. The last one watches for 10 s, it has no clock of its own to turn.

**window-linux**

- A working branch `super/**` no longer waits for a Mac to test its window. `check.yml` builds the window and its tests once on Linux (`window-linux-built`), five machines run a share each (`window-linux-1` … `-5`), one checks the list of what only a Mac can tell (`window-linux-list`), and `window-linux` says the verdict of all. Release branches, `beta` and tags run everything on Macs as before; `scripts/green.sh` still asks for `lint`, `crates` and `window` of a Mac.
- 1,800 of the 1,830 tests of the window run there, from the push to the verdict in 6 minutes 3 seconds when the cache is there, in about 12 without it. The other 30 stand by name in `scripts/window-only-on-the-mac.txt`: what signs and wraps a release, pictures on the clipboard, fonts of macOS, ⌘ in a field and as it is written, parts of the terminal behind the host, quick copies of folders on APFS. A name there that is no test, or a test there that passes without a Mac, fails the list.
- What Linux never sees: `--smoke`, which opens a real window, Metal, the menu of macOS, code under `target_os = "macos"`. A change to those is proven by the release branch.
- The first whole run found a test that was red on the release branch itself: the walks without a mouse covered 24 scenes of 31.
- The cache of the build is written by `beta`, or by the first branch that finds none, without the crates of the workspace.
- The walks without a mouse are eight instead of four, and a share begins with its long tests: they stood at the end of the alphabet and everybody waited for them.

**papers**

- 0.7.0 has three films in What is new (`news/clips/{night,merged,bar}.json`), 3.4 s each: the queue goes on while the window is closed, a pull request walks the road to Merged, a figure changes in the bar and its cell opens. They are drawn after the real screens: the inks, the order of the bars and the place of the ring are those of `home/night` and `panel/changes/road`.
- A film has a sixth ink, `agent`, for what an agent does and for the one main button.
- The lines of 0.7.0 in About and in the headline of the release are the first things of the changelog. The door of a part decides whether it is told: Code and the schedule are not mentioned.
- "What leaves your Mac" in the README names the questions to GitHub and GitLab since `Part::Links` is open.
