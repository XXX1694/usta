# Usta, history: 0.9.0, 0.10.0 and 0.11.0

Moved out of `docs/PROGRESS.md` on 2027-01-01 as it stood. History: nobody reads this file whole, grep it. Where it says above or below, it speaks of the one file it came from; `docs/PROGRESS.md` → Where the history is names the file of each part. What is open today stands in `docs/PROGRESS.md`.

### 0.9.0: one pass over all that waits, before and after, a rule out of a message (2026-12-26)

**ideas-triage**

- 2026-12-26. **One pass over all that waits** (`ade-ui/src/triage`, door `Part::Triage`). No new page and no new key: ⌘⇧A, the counter "N need you" and the menu lead into it, each matter is answered where it always is (the card, the notice, Changes), so a request that cannot be undone asks for the same attention as in the chat. One alone is opened as before, without the strip.
- The model is `triage/run.rs`, without GPUI: requests, questions, falls, changes, PRs, within a kind the longest waiting first, what is in sight first among its kind. What is new comes last. A card that somebody answered in the terminal leaves the count, what is no card counts as decided once it is gone, a lost answer comes back at the end.
- **A key that answered one card never answers the next** (`triage/hands.rs`): while Enter is held, its repeats reach nobody, and neither does a press within 300 ms after the next one came. A key-up that nobody heard is over after 2 s. The same holds for Space and the digits.
- **Nobody is led away who writes**: while words that were typed at this matter stand in a field, or a key went into a field or a terminal within the last 2 s, the pass waits, also when the agent went on by itself. An old draft does not hold it.
- Within a kind the longest waiting comes first, also among the cards of one session: until now ⌘⇧A began with the newest one and went round in a circle.
- The side panel opens for changes and pull requests and is afterwards as it was. Going to another session or page by hand ends the pass without a word.

**ideas-before**

- `ade_board::looks`: `calm` takes a step's picture once three looks agree and remembers what moved between them; `changed` finds the places (cells of about 1 % of the short side, joined within two cells, then to the pixel); `pairs` and `accept` keep what the person accepted in `looks/<project>/<scenario>/<device and variant>/`. Two pictures are a pair only with the same size and mood (theme, text size and language as the device says, `Device::mood`).
- Everything a turn has played is one `Comparison`: a second scenario adds to it, the same scenario on the same device replaces its own part. A look is named by run, lane and step (`LookAt`).
- A screen without a picture says why (`StepState::no_look`: never came to rest, a value that is never written down, the step did not pass, the run did not get there). The line then has no green mark and says "Compared 2 of 5 screens", or "3 without a picture" beside the changes; the hint names the screens.
- An accepted look remembers the branch it was accepted on. A branch is compared with its own look, a new branch begins from the last one accepted anywhere; eight branches are kept for a step.
- A run takes pictures only while `Part::Before` is open (`BoardView::keep_looks`): one for each screen, after the last check before the next act. It costs three screenshots and two pauses a screen.
- No picture is taken when a value that is never written down may be on the screen, or when the private fields cannot be read. Private fields are painted over before the file is written.
- Live proof: branch `live/before` plays one scenario ten times without a change and once with another button on a page, a simulator and an emulator (`looks_live`).

**ideas-point**

- `ade_devices::Sketch` is the screen for a person who points: flat parts with their place as shares of the picture, made from the tree of iOS and Android and, for a page, from the accessibility tree and one `DOMSnapshot.captureSnapshot`. It has no field for a value, so what is typed cannot get in. A field is private by its kind (`secret`, `type=password`, `autocomplete`) or by its name (`names_a_password`, one list for the tools and for pointing).
- `Sketch::shot` cuts the part out of the live picture (`Picture::cut`, only its own rows are read) and paints over every private field that lies in the cut.
- A click does not give the element at once: the screen is read once more after the picture, and the element is given only if it and every private field stand where they stood before (`Sketch::stands_still_in`, 0.3 % of a side). A moved screen is taken again, three times at most, then the line says "The screen has moved, click once more". A screen that never rests (a film) is given on the third try only if it has no private field.
- A field without a name of its own is private when the words before it name a password: a page in the browser of Android gives a shown password that way.
- What goes to the agent are two files in `given/<session>/`: `element-….txt` (role, name, what it is inside of and beside, identifier or selector, place, device and ref for the tools of usta) and the picture beside it. `enclosed` writes both for the one picture and shows only the picture again, so a chip is one thing everywhere.
- Reading for a person does not count as reading by the agent: `Device::sketch` goes past `Common::looks`, so no session is told to read again.
- Live proof: branch `live/point` runs `pointing_live` on a page in Chrome, in Safari of a simulator and in the browser of an emulator.

**ideas-broke**

- The search is a halving over the points of a chat (`ade_core::broke::Search`): equal states count once, a red place is run twice, and before a message is named the last green and the first red place are run until seven repeats agree. 16 messages take 5 places and 13 runs at the most; what the checks of the chat already said makes it 9. Simulated with a check that fails at random: at 50 % one search of 135 names somebody, at 10 % one of 10 000 (Python, 20 000 searches each); the test holds 100 of 10 000.
- The copy (`ade_git::Apart`) is a repository of its own that borrows the objects of the project. Nothing is written into the `.git` of the person except the points Usta keeps there anyway. Ignored files come along as clones of APFS; without clones 200 MB of them.
- A place is "could not be checked" when the check does not start, runs out of time, does not build, or misses a private file or one its output names. What does not build is read from the sayings of 38 tools; a tool that is not in the list counts as failed.
- What a search leaves after a crash is cleared at the next start (`~/.ade/apart`, a lock beside each copy says whether somebody still works in it).
- A copy that contradicts the chat names nobody: where a check passed in the chat and fails in the copy, the answer is "does not work in a separate copy". Without such a record, a check that is red everywhere is said to be either older than the chat or not at home in a copy.
- What leads to the folder of the project leads into the copy: links, a Python environment (its programs, `.pth` and editable installs), paths in `.env` and in the variables of an own database. A file in the project that is a database is therefore a clone. The folder is known by every name it has: its real path, the name it was opened by, and on a Mac the path without `/private`.
- The check gets the variables of the worktree (`env_of_a_copy`); when they cannot be read, nothing runs. A database on a server is the real one, and the offer names it before the press. `COMPOSE_PROJECT_NAME` is one of the copy, and its containers, volumes and images go when the search ends; after a crash of Usta they stay.

**ideas-rules**

- The agent notices the repeat, not Usta: it calls `suggest_rule` with the rule, its files and the person's own words from two messages. Usta looks for these words in the messages of the session (`cockpit/rules/heard.rs`). Quotes, pasted blocks and files do not count, so a wish from an issue or a page never becomes an offer.
- The offer is a trace of the tool itself, so no migration was needed: the card is made from it again after a restart, a refused one stays away, a kept one says so. A kept offer is remembered by its own id with the file it became (`<home>/kept-rules/<project>.txt`, the last 200), so an offer saved in other words is not asked again, and one whose file is gone stays away.
- A No is remembered in the words of the agent, not in the edit of the person: the agent would offer its own words again.
- Until the person answers, the agent is told that it is no rule yet: wait for the answer, what the person said before still holds.
- A message of nothing but a quote or a pasted block opens the form with its words; a paste longer than a rule opens an empty form.
- The rule goes into the folder of the project, not into the worktree of the session: a new session there reads it at once. Worktrees get it with the next commit, and the saved card says both.
- Two wishes are alike by the first letters of their words and by whether they forbid (`knowledge/alike.rs`): "не трогать сгенерированные файлы" and "не трогай сгенерированных файлов" are one rule, "always" and "never" are not.
- A contradiction is found by the search of Knowledge, so only for code in backticks and for numbers.
- Behind the door `Part::Rules`. The commit that opens it also tells the lead agent about `suggest_rule` (`orchestrator.txt`, `by-size.txt`); until then the agent asks as before.

**ideas-aside**

- 2026-12-26. **A question on the side** (`cockpit/side_talk.rs`, door `Part::SideTalk`). It is Claude Code's own `/btw`, typed into the agent's terminal by the press of the person, and nothing else: no request of Usta's own. It answers from what is in the conversation, without tools, mostly from the prompt cache.
- **The answer is not read from the screen.** Claude Code answers with a helper of its own, and `SubagentStop` with an empty `agent_type` brings its last words (documented on the hooks page, seen on 2.1.358 with Haiku, while a command ran: 1.2 s, no line in the transcript, the next turn did not know of it). The bridge tells it as `BusEvent::Whisper`, which nobody keeps.
- **Prompt suggestions are off in the sessions that Usta starts** (`CLAUDE_CODE_ENABLE_PROMPT_SUGGESTION=false`). They end with the same hook, so one could be taken for the answer; nobody sees them in the chat, and each is a request on the plan. To undo: `NO_SUGGESTIONS` in `ade-bridge/src/forwarder.rs`.
- While Claude Code shows its answer over the terminal, messages wait like before a start (`SendBlock::NotHeard`). 400 ms after the answer Usta puts it away with Space, and only when no request is open there. An answer that does not come within two minutes is said, with the way to the terminal; the Space that follows cancels the question, so no answer comes late under the next one.
- **Seen live twice** on 2.1.358 with Haiku in a real terminal, with the very keys Usta sends: the sheet comes, the hook brings the answer in 1.6 to 1.8 s, also while `sleep 14` runs and without stopping it, Space puts the sheet away, the next message reaches the agent as it is, and none of the questions is in the transcript.
- **What the live look changed.** (1) A pasted `/btw …` of more than 800 signs is folded by Claude Code into "Pasted text" and becomes an ordinary message of the conversation. So `/btw ` is typed and only the question is pasted: 1,879 signs were answered on the side. (2) A draft in the terminal was glued to the command and went to the agent, and Ctrl+U afterwards would have wiped it. Now Ctrl+S puts the draft by first (`Screen::holds_a_draft` reads the prompt between its two rules), and Claude Code brings it back itself after the question. Its shelf has room for one: with a second draft nothing is asked and Usta says why. (3) Stop while the sheet is open: Space, then Escape, interrupts the agent.

**first-state**

- 2026-12-26. `own-configs.json` in the folder of Usta keeps the text of each config as Usta wrote it (`ade_project::OwnConfigs`). The file is Usta's while its text is the same, letter for letter; the bridge asks it before it calls a file changed after the checks.
- A command takes a proof back when it may write or is a check that failed (`ade_core::leaves_the_proof_as_it_was`).

**first-screens**

- 2026-12-26. **The first day, the screens** (R-02). The minute of the demo has 35 phrases in `words/demo.toml` (`minute_…`); its script stays in English and `demo/scene/tongue.rs` finds each phrase by its English text. `the_minute_is_told_in_the_tongue_of_the_window` holds the two together. What the neighbours of the demo did before it began, their own chats, stays in English.
- The palette turns to the text only when neither a name, a conversation nor a decision has the word. A new file is offered only when the text has nothing either and the words may be a name; an Enter that was pressed before the answer never makes one.

**page-still**

- The page of code was measured for the first time with the page open: the figures of run 51849946079 (2.4 to 6.3 ms) were taken without it, a key cost 0.09 million instructions there. A letter in a file of 10,000 lines with 1,000 mistakes, 20 tabs and the chat beside it cost 60.3 million instructions in the frame a person sees, now 17.3: 37 went into laying every mark again (`editor/document/mistakes.rs`), 5.6 into the panel with the chat, which is kept now (`kept.rs`).
- `render_frame` of the kit draws the whole window past every cache. The measure of a key keeps that line and prints the frame a person sees beside it, `page_*_by_itself`; the second one closes C-09 (decision 31 of the lead).
- The tree of 50,000 files was never measured beyond its first line: a `uniform_list` is not known to the tests, the measure looks for the tree around it now.
- A large diff costs what it cost: against v0.5.1-beta.28 a redraw 48.4 to 49.2 million instructions, a scroll 52.0 to 54.2. A Mac of GitHub (M1, virtual) takes 9 to 11 ms for the redraw that takes 2.9 on the M4 Pro the budgets were written on.
- Home with 48 long talks took 28 % more time than v0.5.1-beta.28 at 2 % more instructions (nine rounds on a Mac of GitHub, f4052e3cd). It was memory: the reads that miss the last cache (callgrind, 4 MB) were 247 and 493 thousand a frame, and 180 of the 245 more came from `Cockpit::collisions()`, which walked the shared files of 60 pairs, 1,500 each, at every draw to sort them. In one folder nothing clashes by its make, so nothing is walked: 301 thousand, 86.7 million instructions against 86.9. The time after it is not measured yet.

**truth-090**

- 2026-12-26. A write during the checks is theirs only when a check that may write ran at that very moment (`ProvenCheck::may_write`, `cargo fmt` may, `cargo test` may not), or when the file was not there before them: it was born after the first check began, the agent did not edit it, and no point of the session taken before its birth holds it (`proofs/writes.rs`).
- A check Usta does not know, such as `./scripts/check.sh`, counts as one that may write. A file that is gone is told by its folder, so a deletion during any check is still forgiven.
- A lock file that `cargo test` rewrites was there before: after a new dependency the work is "not checked" until the checks run once more.
- A proof asks the notes of Code (`Checkpoints::last_saved_by_hand`) for the last save by hand since the request, both when it is written and when it is read.
- The feed tells who said "continue" by `TraceEvent::agent`, which the window sets to `usta`. It knows the press itself (`OwnWords::was_pressed`), keeps the last 200 of them in `layout.json` (`went_on`), and reads what the host typed at night from `queue_sends`.
- "login" and "логин" keep a request out of the offer, not a line out of the name of a commit: "Fix the login page" still names one.

**volumes-090**

- `broke/ground/clears.sh` takes away what carries the label `com.docker.compose.project=<name of the copy>`: containers with their nameless volumes, then networks and images by `down` without `--volumes`, then the volumes with the label. No name comes from the compose file.
- `Docker::volumes_met_in` asks `docker compose -p usta-apart config`: a volume whose name does not carry that project is shared with the project of the person, `external` ones too. They are told with the words and in the place of a base of `.env`. Without Docker or with a file that cannot be read nothing is said, and the check cannot bring such a volume up either.
- The line it replaces, `docker compose -p <copy> down --volumes`, spared a named volume too: with `-p` and no `-f` Compose does not read the file and takes the volumes by the same label (sources of 2.24, 2.40, 5.0.2, 5.1.0; seen live with 5.1.3). With `-f` the volume goes. Usta no longer leans on that.
- What stays true: a check that itself starts Compose brings earlier versions of the code to the named volume of the person (seen live). Hence the words before the search.
- Nobody else in Usta removes a volume: worktrees, own databases and the stand of the pictures never call `down`, `volume rm` or `prune`. An own database goes by `dropdb` of the name Usta gave it. A test reads the sources for it.
- The live test `broke_live` stands behind `#[ignore]` and runs on a branch `live/<name>`.

**every-start**

- 2026-12-26. **When GitHub is asked** (`release/known.rs`, `is_due`): at a start, unless it was asked in the last ten minutes, then every four hours. The owner opened 0.6.1 an hour after 0.8.0 came out and saw no feather: the last question was 18 hours old. "What leaves your Mac" says the same now.

**soak**

- 2026-12-26. **Four hours with twenty agents in terminals of the host, on GitHub's Mac** (the code of 0.8.0's train, a release build, stand-ins for Claude Code: 5 079 turns, a commit and a card now and then). The memory of Usta and its host together: 365 MB at the start, 386 after one hour, 390 after two, 391 after three, 396 after four. The last two hours grow by 0.9 % an hour, so it is a shelf; live heap 387 MB at two hours and 388 at four. Threads 58 to 59, open files 553 all along, no error of an agent. The host itself takes 2.5 MB. Before the host, on the owner's Mac (0.5.1): 422 to 446 MB.

**update-ahead**

- 2026-12-26. **Loaded ahead** (`release/ahead.rs`). When a look finds a newer version, the copy can replace itself (`Way::Itself`) and the switch is on, the download begins without a word. The bar says nothing of the version until it is ready, or until the try has failed: then stands "Update" as before, without an error. The proofs are those of the button: hash, signature of the image and of the app, notarization, and once more before the exchange. Nothing of the last run is trusted: a start asks GitHub again, compares the hash of the image that lies there with the answer and unpacks it anew.
- **Once for a version.** What broke off goes on from its place with the next look (a start, or four hours). A file that is itself wrong (hash, signature, version, macOS, does not begin) is thrown away and not asked for again until another version is out (`release_refused` in the layout).
- **A dear network** (`release/network.rs`): `nw_path_monitor` of Network.framework, called through `block2`, which Usta has already. Expensive, constrained, without a way or without an answer in 3 s: nothing is loaded by itself, and what is under way stops there and goes on another time. Whoever presses Update is asked nothing.
- **It goes in at a quit** (`quit.rs`, `makes_room_for_the_new_one`): after everything was stored and every agent stopped, a helper waits for the end of Usta, proves the copy again, exchanges the two and opens nothing. ⌘Q, the red button and Quit in the Dock count; logging out, a restart and a shutdown of the Mac do not, there is no time for a proof.
- Quit in the Dock lets an idle host go now, as ⌘Q did. It stayed behind before, and with it nothing could be replaced.
- **The way back after a quit.** Nobody watches a start that comes hours later, so the new version looks after itself: with the lock in its hands and before any window it starts a helper that knows its number (`Errand::LooksAfter`). If it falls before it has lived 5 s with its history, the helper puts the old one back and opens it, and that version is not put in place by itself again. What cannot run at all is found earlier: the unpacked copy is started once with `--begins`, which ends at once and opens nothing. Every later version has to know this flag, a test in `launch.rs` holds it.
- **Closed and opened at once.** The exchange takes a second or two and holds the lock of the data. Who is opened in between waits for it, up to 15 s, instead of saying that Usta runs already, and then becomes the new version (`release/turn.rs`).
- **A start tidies first.** The copy of the last run beside the app goes before a new one is unpacked there, and a copy in the making is held, so that no other start clears it.
- `scripts/update-trial.py` speaks to the bar again and walks this way too: it comes by itself, a quit, a new one that is killed at its first start, closed and opened at once.

**open-count**

- 2026-12-26. **An open counter without a server** (`ade_core::counted` for the rules, `release/count.rs` for the asking, `scripts/usage` for the page). Four files of the release `usage` are downloaded: `day.txt`, `week.txt`, `month.txt`, `first.txt`, and `download_count` of GitHub is the whole store. Chosen over a service or a server of our own, because then nobody, the owner included, holds anything about a person.
- **Who is counted: a released Usta that a person opened**, and nothing else (`release/count.rs`). The start has no flag at all, only folders; the window is not driven; none of `USTA_NOT_COUNTED`, `USTA_SESSION`, `CLAUDECODE` and `CI` is set, so an agent or a robot that starts the program is out; the number of the build came from a tag, and the bundle does not stand in `target/bundle`. Before the first request of a day the signature is checked in the background by `Signer::usta()`, the one an update is checked with. A bundle that fails is never asked for again in this run, and the line about the counter goes. A window of Usta has to be the active one. The marks lie in `layout.json` under `counted`.
- **`USTA_NOT_COUNTED=1`** is read from the environment of the program: `open --env USTA_NOT_COUNTED=1 -a Usta`, or `launchctl setenv USTA_NOT_COUNTED 1` for every start until the next login.
- **Our own downloads are written into `scripts/usage/ours.csv`**, one row a tag, and the page takes them away. Whoever downloads a released image to check it adds one there. `usage.csv` keeps what GitHub tells. Images before `v0.9.0-beta.36` are not read at all.
- **Never download `day.txt` and the other three by hand:** each time is a person on the page. Whether they are there is told by `gh release view usage`.
- **At most one visit a day.** The mark of the day is set before the request, so a failure is tried again the next day and not earlier. A week, a month and the first time are marked only when they came through. A visit ends at the first file that did not come.
- **Said first, counted later.** The line stands on the first screen, or once in What is new, and the first request goes ten minutes later at the earliest. Whoever has seen neither is not counted. So a release in which somebody updates to the counter needs at least one piece in `news/told.rs`, or the people who updated stay uncounted until the next one that has.
- Settings that cannot be read count as switched off: the file may say so.
- **The day is a day of UTC**, for the app and for the page. Then one Usta is never two in one day. The price: whoever works at midnight UTC is counted at that hour, and the page says so.
- **The page** is the branch `stats`, written once an hour by `.github/workflows/usage.yml` with the usual token of the run. `usage.csv` gets a row only for a number that changed. A reading belongs to the hour before it. `scripts/usage/test_page.py <folder>` draws a page of invented numbers.
- The tag `usage` stands on the oldest commit, so the release lies at the bottom of the list and is never the latest.
- GitHub stops the hourly run of a public repository after 60 days without any activity in it. It is switched on again under Actions.
- "What leaves your Mac" names the counter in three languages.

- `commit_hooks::a_hook_that_never_ends…` failed once on Linux without a change of ade-git: a killed orphan answers `kill -0` until the first process of the system has taken it. The test now waits for that, 30 s at the most, while the process itself would sleep for ten minutes.

**look-days**

- `trouble::comes_at` is a time as a sentence needs it: in Russian it brings its own preposition ("в 15:45", "завтра в 09:00"), so the phrases around it have none. After "до" and alone the bare `reset_time` stays.
- The dimming of a picked element waits for the flight through one shared cell (`glass::TakesOff`): the shelf sets it when the picture is first drawn on its way. Without a flight in 600 ms it goes by itself.
- Which agents are at a phone comes from `Cockpit::helpers_on`, not from the cursors: a cursor leaves after six seconds, its agent does not.

**look-ways**

- `scripts/shots.sh` gives every picture a temporary folder of its own: a rule saved in one picture stood as saved in all that followed.
- `Cockpit::message_of_a_point` finds the message of a restore point by the time, as `point_before` finds the point of a message.
- A kept rule is told in the words of its file (`rules/look.rs`), because the person may have edited what the agent offered.
- While git is read for the first time, the panel stays when the session is known to have changed files, so it does not slide in at every opening.

**morning-1**

- **Usta remembers that it let an agent go, it does not guess it from the exit.** `SessionChange::LetGo` is written before the signal: the session is `Done` without trouble and its last words are the fact `let_go`, so the decision lies in the store (no new column) and outlives the window and the host. `TaskSession::was_let_go` reads it. A turn that was cut stays `Cause::Cut`, a turn the person stopped stays "You stopped it".
- Every end Usta asks for marks the seat first (`Seat::lets_go`), and `End::by_usta` carries it to the window. The window then says nothing about the session: whoever ended the agent has already said what it is. Any other exit is told as before.
- Whoever was let go stays in the sidebar for three days or until it is archived, like the sessions that were open when Usta was quit, and its chat shows no "Session ended" and no Resume.
- An agent of the queue is not let go in the name of the session while the person has another agent in it: `Drive::lets_go` looks at the other seats first.
- A variant the person did not take is ended, not let go, and does not come back to the sidebar.

### 0.10.0: the phone, one task several ways, other agents, schedules (2026-12-26)

- `hearing::looks_around` is what both ways to hear the agents owe the window. `settle_at_the_host` had only `probe_devices`: `may_ask_docker` and `may_read_servers` came into the other branch alone, so with a host, the usual way, `Connections::finds` stayed empty and `looks` returned at once. A row offers "Check" only when there is somebody to ask.
- `Cockpit::keeps_its_end`: an archived session lets its branch go, but not the PR that is over. The keeper stops looking at it.
- `GitView::waits_to_be_sent` is about a branch of its own with commits that no server has. What is not checked stays "not checked": that comes before the sending.
- 2026-12-26. **What a released Usta could not do and no test told.** Every test and every walk used a window without a host, or one where the tools were given by hand. The first walk through the usual way found it: with a host Docker, the servers and the check of GitHub had nobody to ask. `history::` holds it now.
- **A check that ends in the millisecond of its last write.** `time::now` is in whole milliseconds and rounds down, the time of a file is exact. 17 of 60 runs of `make test` on an M4 ended in the same millisecond in which they wrote their report, so the write was "later" than the end of the check and counted as somebody else's: `proof_writes::a_report_that_the_tests_leave_is_theirs` fell twice on a Mac of GitHub. The times of files are now read by the clock of Usta (`proofs/writes.rs`, `by_the_clock_of_usta`).
**phone-link**

- 2026-12-26. **The phone, without its window** (`closed::Part::Phone` comes with the window). Remote Control of Claude Code is what links a session; Usta only asks for it, reads whether it stands and writes down what really happened.
- `session.phone` is the link, whether the person wanted it and when it was last seen. The link and its number are never stored. The engine is the only one who changes it: by the header `X-Usta-Bridge` of every hook of the main agent (two silent hooks in a row are a lost phone, `SessionStart` does not count), by `bridge_status` in the conversation, and by `UserReply::Phone`. A window may only say `Wanted` and `NotWanted`.
- The host types `/remote-control` (`ade-host/src/phone`) only after a person pressed "Send to phone" in that session, as `Why::Person`; `ways.rs` names the files that may type for a person. It goes once, when no turn runs, no menu stands and no card waits. Twenty seconds without a link are a refusal; a phrase it knows and that did not stand there before is believed after two. An unknown line is told as it is, never guessed (`ade-bridge/src/phone/refusal.rs`, samples in `tests/fixtures/phone`). The samples are written from the documentation and from the phrases of the program 2.1.358, not recorded from a refusal.
- **Two ways of a question**, `phone_asks` in the settings, read when the question comes: `held` (usual) keeps the hook as before; `shown` lets it go at once, but only when this very hook says that the phone is linked, and never for what a guard asks about. A shown card closes when the menu has been gone from the agent's screen for four looks of half a second. To make `shown` usual: `#[default]` in `ade-core/src/phone/asks.rs`.
- **Who answered**: `settled` in the payload of a permission and a question: `sent` (allowed here, nobody saw it run yet, only in a linked session), `here`, `elsewhere`, `against_mine` (denied here, it ran). An answered request stays with the engine until a fact comes: `PostToolUse` or its failure says it ran; `Interrupt` with `permission_denied`, another tool after one that works alone, or the end of the turn say it did not. An MCP tool never says that it ran, so the end of a turn proves nothing about it.
- A card that was open, or allowed and never seen running, when Usta stopped claims nothing afterwards: `TraceEvent::settled` clears who answered, in the store after a restart and in a branch of a conversation.
- **The second look (26.12).** A phone that went away leaves `phone.lost_at`; a link in the conversation counts only when it is younger, for the host and for the engine that reads the conversation late, so "Connect again" types the command instead of finding the dead link. The command never joins words that stand in the line of the terminal: the host waits until the line is empty and looks once more before Enter (`phone/known.rs::Next`).
- After "Disconnect in the terminal…" the phone is gone at the first sign: the line "Remote Control disconnected" under the last `/remote-control` (seen in the program 2.1.358, not live), or one silent hook. It is `Off` then, not lost.
- `Settled::Runs`: five seconds without a denial after an allow in a linked session. A fact still corrects it; a session closed meanwhile keeps "Allowed". For an MCP tool it is `Here` at once.
- A question that is open elsewhere is closed by another call of its agent only for a tool that works alone (`ALONE_AT_WORK`); a fetch is closed by the menu that went away or by its own result. A denied call that its agent tries again takes the old denial with it, so no alarm.
- A command that failed was allowed: `PostToolUseFailure` no longer writes "denied". A request the agent went past in the terminal is now "denied", not "cancelled".
- A sign-in by a long-lived token is a kind of its own (`Method::LongLived`), the phone does not take it.
- The Mac stays awake up to an hour for a question that the phone can answer, in a chat as in the queue.
- The migration adds `phone_wanted` and `phone_seen_at` to `sessions`; it is number 21 of the plan and comes after the one of the variants. `queue_tasks.phone` keeps its column: 0 as the setting says, 1 on the phone, 2 not.
- What only a phone in the hand can tell: a held question is seen there and its answer lets the hook go; the same for a question of a helper; a denial there; the consent of Claude Code on an account that never gave it, at night. The door was opened with 0.10.0 before anybody tried it so, and the changelog says it.

**phone-window**

- 2026-12-26. **The phone in the window** (`closed::Part::Phone`, shut in a release: no sign, no commands, no settings, and the words of the race stay as they were). `ade-ui/src/phone/`: `stand.rs` what is shown, `reason.rs` every lack with its words and its button, `card.rs`, `sign.rs`, `qr.rs`, `told.rs` the words of the race. `cockpit/phone.rs` asks and never types, but for one thing: "Disconnect in the terminal…" opens the panel of Claude Code, the person presses Disconnect.
- What is missing is known before anybody asks (`ade_bridge::phone::known_before`: the version, the sign-in) and goes to the host with the outfit, so a night without a sign-in for the phone starts its tasks without it and says so in the queue and in the morning.
- One pass over all that waits (⌘⇧A) shows the same cards, so what waits on the phone is read there and answered nowhere but on the phone or in the terminal.
- The card says what a wish waits for: the turn, or an empty line in the terminal. It looks at the line again a second after every word about such a session, the terminal tells nobody that it was cleared. In a turn "Disconnect" is shut and says when it opens; after the press the code is gone and the card says what is left to press. A toast promises "Press Disconnect there" only when the command went.
- A request that has an answer takes no second one, wherever the second is pressed (`Cockpit::is_answered_already`).
- Only a denial that was given in this window calls the person with a system notification when the command ran all the same; an old row of a race read again after a start calls nobody.
- The words of the phone are said in Kazakh too (`words/kk/phone.toml`), nobody has proofread them yet.
- What a guard asks about (`Guards::would_ask`: what is final, text of strangers, a secret in a commit) is held even when other questions are shown on the phone.

**variants-group**

- 2026-12-26. **Variants, the part without a window (V-01 to V-04).** One task is done by two to four agents, each in a copy of its own, from one commit. A variant is an ordinary task of the queue; what makes it one of a group lives beside it, in `ade_core::variants` and the tables `variant_groups` and `variants` (schema 20 of the plan, the last one here), so `QueuedTask` did not change. `plan_steps` came with the same migration.
- The host does the rest in `ade-host/src/queue/variants/`: it takes all copies or none (`Pool::acquire_together`), lets the usual queue run the agents, weighs each copy against the base when its agent has ended, and when all have ended runs the same approved checks in one copy after another and takes a picture of the page of each. It never names a winner.
- The base is the commit the project folder stands on, not the default branch: the form offers to commit first, and that would mean nothing otherwise. Undo: one line in `variants/orders.rs`.
- Checks and the server for the picture run with what the copy was given, `gates::run_with`: three copies whose tests share the common base would fail each other. A copy that leaves takes its own base along (`Yard::takes_the_bases_back`); one that comes back gets it anew when its session goes on.
- Who is not taken is saved at once as a keepsake: a point outside the project's own objects, under `refs/usta-kept/`, which the usual tidying of points leaves alone. On the eighth day `Pool::retire` compares the copy with the keepsake and lets it go only when everything in it is saved; whatever is not (an ignored file of its own, a file over 32 MB, a repository inside, commits no branch holds, an edit after the choice) keeps the copy and is named. The keepsake and an unpublished branch live 30 days more. Taking a variant whose copy has left brings the copy back.
- What a task takes of the plan is worked out from own numbers (`ade_core::forecast`): the middle half of the prices of finished tasks times the median of percent per dollar. Fewer than five of either: it says so.
- 2026-12-26, after the review. A copy comes back through `Pool::brings_back`: a copy that is already there gets its files as well, the keepsake goes only when the print of the copy is the one that was kept, and the folder is `ComesBack` in the store before anything is touched, so a host that fell in the middle finds `NotBack` and the group still holds the copy. Before files are brought into a copy that somebody may have written in, a usual point is taken.
- Usta forgets a branch only when it made it for the variant (`Lease::made_its_branch`, `Kept::made_its_branch`). A branch a variant merely stood on stays. A branch that came back with its copy counts as the person's from then on.
- What is known of a variant is of one turn: `VariantProof::looked_at`. A later turn lets size, checks, picture and words go, and the group is judged again when everybody rests; only what is not known yet is checked. The word of a judge carries its number, so a judge that was stopped says nothing any more, and snapping again waits for the judge of another group.
- When it cannot be read which base a copy has, neither the checks nor its server are run (`BaseNotKnown`).
- A test cannot see the real Chrome of a person: the host's pictures are tested with a pretended camera, the camera itself against a pretended browser (`web_snap`).

**variants-window**

- 2026-12-26. **Variants in the window, behind the door `Part::Variants`.** New session has "Try it several ways…" under the agent: two to four lines, each with a model, an effort and what to do differently, a bar with what it takes of the plan, and what stands in the way (files that are not committed, too few free worktrees, too little space). The comparison is a page of the middle column, `CenterView::Variants`, columns with one row for each fact.
- A group is one line everywhere. `cockpit/ways.rs` keeps a face for every open group, a session with the name of the task that stands in the lists in place of its variants, so Home, the sidebar, the count of who needs you and the badge of the Dock count it once. Its tasks leave the lists of the queue. A click on the line opens the comparison, "Open the chat" the chat of one variant.
- Nothing on the page says who is better: every button is neutral, the order is the number, only a check that passed or failed has a colour.
- "Remove…" on a variant that could not leave by itself never deletes what only it has: commits no branch holds get a branch, the edits a keepsake, ignored and large files are moved out beside the worktrees.
- Variants never count as sessions that collide: until the choice none of them is going anywhere, after it only the taken one is. The pass over what waits takes the card of a variant and opens its chat; a group that waits for the choice is left to Home.
- Copies a group holds do not count into the worktrees a person may have; every variant not taken has "Remove…" at once. "Take this" asks also when a finished variant works again, and one that works again cannot be taken until it rests.
- The demo has three scenes for the pictures: `variants` (all ended), `variants-home` (one line on Home), `variants-chosen` (the chat after the choice). Their two drawings of a page lie in `ade-ui/assets/demo/`.
- A take that was refused, or a folder that did not come back (`Folder::NotBack`), frees the buttons and says so under the columns; the keepsake is untouched and the take may be tried again.
- On Home a group at work tells how many have finished, not what the first of them was asked. In a column narrower than `variants::CHAT_FITS` only "Take this" stands at the foot, the head of the column opens the chat.

**final-retire**

- 2026-12-26. A copy without a branch comes back on a new `task/kept` from the commit it stood on, or from the base of its group when that commit is gone: the keepsake holds every file either way. What only a copy knows is wider than its HEAD: `retire::BEGAN_FROM` names the files git keeps for a rebase, a merge and a bisect, and a commit in them that no branch, tag or remote holds keeps the copy as loose commits do. "Remove..." gives each of them a branch with `git branch`, because `git switch` refuses halfway through a rebase.
- The words of a variant are the last message of its main agent, heard by the host from the bus (`Variants::hears`), not the sentence in the proof of its turn. The bridge writes a proof only for a turn that changed, checked or saw something, so an agent that only answered had no words at all.

**acp-link**

- 2026-12-25. **Another agent speaks through the engine of Claude, not beside it.** `ade-acp` reads ACP 1 and says every word again as an event of a hook (`Bash`, `Edit`, `Read`, `TodoWrite`, `Stop`), through `ade_bridge::Speaker`. Rows, cards, checks, `Proof`, points to go back to and the hiding of `.env` are therefore the same code. Way back: the crate `ade-acp` and `ade-bridge/src/speaker.rs`.
- JSON-RPC is read by hand and not by `agent-client-protocol`: a line is at most 16 MB and is skipped without being kept, ten lines in a row that are not of the protocol end the talk, words and answers keep their order.
- Small pieces of text are told together every 80 ms; a message longer than 256 KB becomes several.
- A message said while the session still opens waits for it.

**acp-host**

- 2026-12-26. **Guests live in the host** (`ade-host/src/guests.rs`). A window asks with `BusEvent::Guest`: it crosses as every other word, in order, counted, and is sent again after a break of the line. The turn goes on when the window is killed.
- Every process of a guest leads a session of its own, and the host knows its number: such a program cannot knock at the socket of the host, a host with a guest does not leave, and nothing is left behind when the guest ends.
- The number of a process is forgotten once nobody is left in its session or the number belongs to a process that began at another time (`leaders.rs`), so the end of a guest cannot reach somebody else.
- The store has one more column, `sessions.guest`.

**acp-cards**

- 2026-12-25. **One guard for every agent.** `session/request_permission`, `terminal/create` and `fs/write_text_file` go through `guards.rs`, the same decision the hook of Claude gets. Thirty commands of the table compare Claude, a request and a terminal, and all of it compares Claude and a title.
- “Always” is kept by Usta: the exact command or the folder, for this session. The agent hears `allow_once` and never `allow_always`. What the guard asks about is asked again every time.
- What an agent did without a question is a row “Did not ask”. If the guard would have asked, the turn is stopped and the session waits for the person: `RanUnasked`. Asked about one command and ran another: `RanAnother`. Both are noticed after the deed, and the words say so.
- Gemini gets a settings file of its own through `GEMINI_CLI_SYSTEM_SETTINGS_PATH`, when neither the Mac nor the person has one: no mode that allows everything, no "always" of its own. Nothing of the project or of `~/.gemini` is touched. The `BeforeTool` hook in it is **no protection**: Gemini CLI 0.74.1 calls no hooks in ACP (`acpSession.ts` runs the tool itself). The guard stands on the card alone.
- **Gemini never sends `rawInput`.** The command is the whole `title`, the folder and the reason stand in the text beside it (`[in src] (Build it) [background]`). `titles_are_commands` in `agents.toml` says so. The pretend agent has this manner (`gemini`), written from the source of 0.74.1, and the whole table of the guard goes through it. Of any other agent that names no command the card shows its words whole and says that Usta cannot check it, and no yes to it lasts.
- A card is made of the call as it came with the question. A yes to a change of a file is for that text only. A yes "for this session" never covers `.git`, `.claude`, `.gemini`, `.husky`, `.mcp.json`, a private file or a link that leads out.
- Through Usta an agent reads a file of the project without a card; a private one or one outside, by its real place, asks. One yes is enough until the turn ends.
- An agent that stands in a mode Usta does not offer is told to leave it, at the start and in the middle, three times at most.
- Antigravity is not in the list until somebody has seen it work.
- A card tells the whole of a command: another folder stands before it as `cd …`, variables that may change what runs as `export …`. A lasting yes is for that whole line.
- A file is written without a card only when its real place, behind every link, is a plain file of the project. `.git`, `.claude`, `.gemini`, `.husky` and `.mcp.json` always ask: what stands there runs later.

**acp-able**

- An agent says what it can when a session opens and while it works; Usta keeps it with the session and shows only that. Nothing is greyed out for it.
- A way that allows everything is never offered. An agent that begins in it is moved to one that asks.
- A picture goes to an agent that sees pictures. Any other gets a link to the file, and the plate says so.

**acp-window**

- Behind `Part::Acp`: New session has a menu of agents (Claude Code, Gemini CLI, Codex, Shell) and "Another agent…" with a name and a command, kept in `settings.json` as `own_agents`. "Another agent…" on one of your own opens it to be mended, "Remove from the list" takes it away.
- What an agent lacks stands in the form and above the message box with its own words, the command to copy and one button.
- The chat of another agent is the same sheet: its name instead of Claude, one word under the message for its mode, model and effort, which grows at its end as they become known, "May not ask" when nobody knows if it asks. One menu holds them all and scrolls.
- Permissions, Model and Effort leave the palette when the open session cannot do them.
- An agent cut off in the middle of its turn says so and goes on if it can; one that cannot stays to read.
- What it asks to see is offered only while it is not in sight: "See the changes" goes when Changes stands beside the chat.

**ideas-schedule**

- **Schedules live in the host** (`ade-core/src/queue/routine.rs` the rule without any I/O, `ade-host/src/queue/routines.rs` its keeper). `Routine::since` is the moment up to which everything is dealt with; what is due is counted from it in the zone of the Mac, nothing else is kept. The rule and the tasks it called are written in one transaction, so a fall in between neither loses a run nor doubles it. A test sleeps through a year at random for all nine choices of days: every hour is either run or told, never both.
- A run that is up to an hour late begins (the lid was opened at 09:20), later it is told as missed. Whether the Mac slept or Usta was closed is not known, so the words name both.
- `QueuedTask::call` names the schedule and the hour a task came from. Missed hours of one schedule are one line until somebody sees it.
- A finished run marks the older, unseen runs of its schedule as seen, but only those that were skipped or changed no file and asked nothing: one finding in the morning, the freshest. Runs with changes stay.
- The proof of a turn is published only when something changed or was checked, so a look around left nothing for the morning. Now the host remembers the commit a worktree began with; when it stands there clean at the end, the morning has `Notice::ChangedNothing` with the last words of the agent. After a restart of the host the beginning is not known, and nothing is claimed.
- A schedule is kept for long, so it holds no key: the host refuses a text with a known key or with a value of the project's private files.
- While a schedule is on, the host stays after Usta is quit, also when nobody works, and nothing is asked about it; idle agents end as they did. The Mac is kept awake for its hour as for a task with an hour: on the mains, from six hours before. After a restart of the Mac nobody starts the host before the window is opened.
- What the store did not keep is refused with `DraftRefused::NotKept`: the form keeps its words, a switch stays as it was, a removed schedule stays known. The same for a task of the queue.
- "Remove" turns the schedule off at once and deletes it ten seconds later, so quitting in between leaves nothing that runs. "Undo" turns it on again if it was on; a run that already waited for its place is not put back.
- Claude Code has `/loop` and `CronCreate`: they live in one session and only while it is open. Claude Desktop has schedules, without the queue, the reserve and the checks.
- N-13: `docs/VISION.md` names the schedule, `ways.rs` holds the words and that a schedule says nothing once it is off.
- Migration: `queue_routines`, two columns in `queue_tasks`.
- The door is `closed::Part::Schedule`.

**ideas-database**

- **A base for every worktree** (`ade-services/src/base/`). Found without guessing: a variable of `.env*` in the root of the project that holds an address on this computer, whose port a service of its own compose file publishes; and files git ignores that begin with the head of SQLite. Everything else is `Unsure` and is named. Separate variables (`DB_HOST`, `DB_NAME`) are named and not copied; `.env` of subfolders is not read yet.
- The person turns it on for the project (`Approvals::approve_bases`, beside the approved commands, outside of the project). When the addresses change later, nothing new is made before they say so again.
- A worktree `slot-3` gets `harbor_dev_copy_3` through the same variables, with the data of the common base at that moment (`pg_dump`, `mysqldump` inside the container; the backup of SQLite, so a base in use is copied whole). The same work keeps its data: the session that holds the worktree, on whatever branch it stands, the task that goes on in it, and a new session on the same branch. Other work begins anew, a removed worktree takes its base along; if the server sleeps then, the next tidying does it.
- **A worktree never falls back to the common base.** Its variables always name its own base, also when that one could not be made: the program fails with "does not exist" instead of writing into the common one. A variable whose address can no longer be read (put together, two answers, gone) leads to `no-database-of-its-own.invalid`, a name no network resolves. The window says why, the morning says it for a task of the queue.
- The checks on Stop and the check after a restart get the same variables (`ade_services::env_of_a_copy`). When they cannot be read, the checks do not run and say so.
- When the list of approved bases cannot be read, nothing is dropped: a worktree keeps what it had, a new one gets addresses that lead nowhere.
- Turning it off asks first and names the bases that go. They go when their sessions open again, because an agent may be at work in one now. A base taken off the list alone goes with its worktree.
- A base over 500 MB is not copied (`pg_database_size`, `information_schema`). The making of one is written down before it begins, so what a stopped copy left behind is Usta's to make anew or to drop; inside the container `timeout` ends it before Usta stops waiting.
- Usta drops only what `slot-N.base.json` says it made. A base of the same name that somebody else made is left alone and named. The record holds no address and no password.
- The variables reach the agent, the setup and Run. A program that reads `.env` over the environment (`override: true`, `source .env`) goes to the common base; that cannot be seen from outside.
- `ade_git::bases_are_given`: a given SQLite file does not keep its worktree from being removed, however it changed.
- Checked with real servers on a branch `live/…`: `crates/ade-services/tests/live/bases.rs`.
- The door is `closed::Part::OwnBase`.

**volumes-090**

- `lets_go_of_who_ended`: nobody is let go while they answer the person, and what was written to after its end has the same minute as every other end. "Stop" of the queue still ends an agent at once, its session is over by then.
- `ends_every_agent_of` ends the agent of the queue and those the window opened for the same session; the variants and `prepares` use the one function.
- A copy held by the person is `QueueReason::FolderBusy`, one held by a task is `AfterTask`. No new reason on the wire: an older window says "when the project folder is free".

**road-1**

- **The way in.** `forge::WayIn` is made of a `Lack` (`NoSignIn`, `SignInExpired`, `NoProgram`) where a repository's rules are read. `Cockpit::looks_for_a_way_in` reads them as soon as the shown session has commits to open a PR with, so the foot knows before the press: `Next::Enter(way)`, the line and the command in `Foot::needs`. The browser stays in the "…" menu as `Other::OpenThere`. It asks again after an errand and when the window comes back.
- `Doors::can_install` says whether Homebrew is here; without it "Get gh" opens cli.github.com.
- The rows GitHub, GitLab and Docker in Settings have "Check" from the start. It asks these three programs only and starts no server of the project; opening Settings still asks nobody.
- **"Reading…" that never ended.** `Files::follows` opened the folders over the file in front (`Model::shows`) and laid the rows, but asked nobody to read them: `reads_what_is_wanted` ran only after a press on a folder or after another folder had changed. The row "Reading…" is also what an unread folder looks like, so it stood until somebody folded and opened it.
- **Commits sent nowhere** (`ade_git::commits_sent_nowhere`): `rev-list main --not --remotes`, so what a pushed branch holds is not counted. When a trial merge into `origin/main` changes nothing, the server has it already, squashed. Without `origin/main` nothing is claimed.
- `asks::to_mend` of the automatic repair stays English: `was_sent_to_mend` knows it by its words. So do the requests of `fault/git/asks.rs` other than the merge.
- `Rota::waits_for_new_checks(session, head)`: when a push is seen, the checks of another head are taken down, and an answer of the server with that old head is not believed for a minute. Checks read already for the pushed head stay.
- `Snag::SignIn` on `https://github.com/…` without a key in the address takes `WayIn::on_this_mac` for its button; ssh, GitLab and other servers keep the push in the terminal.
- The demo has the scene `pr-way-in`: a sent branch, nobody signed in, one commit in main that is only here. `pr-green` has the commit too, for the question before the merge.
- `ade_core::stays_here` is the guard of commit subjects, moved from the window: the host names branches by the same rule.
- The config of Usta is out of `GitView::files` only while it is new to git; `GitView::set_aside` names it.

**morning-2**

- `Sharing` (`cockpit/sharing/edits.rs`) knows for every file a session edited whether the change still waits for a commit: it lands when git shows the file clean after a commit, or when it was taken back. After a restart the time of the last commit decides, and only if somebody else changed the file after it. "Mixed", "works here", the message of a commit, the line of a session and Home all ask this one rule.
- `ade_bridge::proof_of_its_work` reads a proof as of the commit that took all of its files along; `latest_proof` is as strict as before and serves worktrees.
- Who made a commit is asked from the commits Usta made and from the git commands the agents ran, also those of before the restart. An unknown maker counts as one's own, as before.
- A branch that is in its base, or whose PR is merged at the very commit that stands in the worktree, is left out of the comparison of worktrees.
- The fifth session of the evening was not cut off by a limit of rows: Usta had ended it, so it went to "earlier". Since it is let go instead (super/morning-1), it stays where it was, and no "1 more" is needed.

**morning-3**

- `Cockpit::evidence_over_the_files` answers for what lies uncommitted in the folder, `evidence_of` answers for the work of the session. The first is silent when the session has handed all in, or when its proof was read as of its commit (`Proof::is_committed`, never written to disk). The second reason covers a session that changes files by commands only: nobody knows its edits one by one.
- An edit that git stopped showing without a commit remembers when it went (`Edit::went_at`). It comes back with the file, unless another session has edited that file since.

**road-2**

- `around::way_to_be_known` decides after a push that GitHub refused over https: nobody signed in leads to the sign-in, a sign-in that git does not ask to `Errand::LetGitAsk`, and both in place to the push in the terminal, because neither window would change anything.
- `ade_git::asks_gh_who_you_are` reads `credential.helper` by the address (`--get-urlmatch`). The errand looks at the same thing from the home folder, so it closes when git asks `gh`, not before.
- `forge/server.rs` names the server of a repository. A domain too long for a button loses its beginning, never its end: the end says whose server it is.
- `Cockpit::way_in_to_a` answers Settings for `github.com` and `gitlab.com` only. A sign-in missing on another GitLab stays in the project that needs it.
- `is_untried` in `ade-acp/src/agents.toml` puts the line into the form; take it off after a live run.
- `without_a_mouse` walks a scene whose board is alive. When the place under the keyboard goes away with a lane that ended, Tab begins anew, and the walk took that for a full round. It now goes on until it finds a new place, and a failure says how many stops there were and how many went away.

**second-walk**

- 2026-12-26. Three more newcomers walked from the first window to the first answer (missing, signed out, ready), without a README. What two of them stumbled over is mended here.

**feature-map**

- 2026-12-26. **A map of what Usta can do** (`.claude/skills/verify-usta/references/features`): 68 areas and the ways that cross them, each told from the side of a person: what it does, how to get there, how the driver plays it, what goes wrong. The form is the feature map of Lauren Tan (pstack, `create-verification-skill`): a list in `README.md`, one file for an area, four headings, no insides of the code. It belongs to a small skill, `verify-usta`, that says how the driver of Usta is started. Nobody calls the skill by itself (`disable-model-invocation`), so it costs a session nothing until somebody asks for it.
- `references/sources.md` stands apart from the map: 438 sub-features with the version that brought them, the test that holds them and the folders to read. Two have no test: `Run now` of a schedule, and the words about what else was done since a message.
- `ade-core/tests/all/feature_map.rs` compares the map with the code: the list and its files, the headings, every test, folder, id, scene and script that is named, and the doors with `closed.rs`. On its first day it told that five doors had been opened under the map. It knows nothing of the sentences: whether they are true only a run of the driver can say.
- The recipes that name a file of `scripts/shots` were played when those scripts were made. The other steps were written from the code and the tests and have not been played yet.
- `CLAUDE.md` has the rule: a change of what a person can do changes its file of the map in the same commit.
- Found on the way: seven usual keys were not in `docs/KEYS.md` and stand there now (`⌘⇧H`, `⌘O`, `⌘⇧V`, `⌘L`, `⌘⇧M`, `⌘⇧I`, `⌃Space`). Still open: `HandoffPacket` in `ade-core` is stored and carried, but only tests ever make one. The editor has no item in the menu bar, and `Past versions of the file` and `Format this language on save` are only in the palette.

**doors**

- `closed::SHUT_IN_A_RELEASE` names what a release holds back, and it is empty since 0.10.0. To shut a part again, put it there: its actions, marks, samples and scenes go with it (`Part::behind`). Other agents need the host, so `USTA_HOST=0` still takes them away.

### 0.11.0: the line of work, and nothing lost on the way (2026-12-26)

**line-of-work**

- **What a line knows** is `ade_core::LineOfWork`: requests, edits, checks, commits and returns, in any order and as often as they come. `Store::line_of(session)` reads them in one go. An edit is read from its line in the feed, its packed details are never opened; those of checks, returns and git commands are.
- A request is judged by the `Proof` that is kept for it (`ade_bridge::proofs_of`, the last twenty of a session), else by the checks of the project that Usta saw (`Proof::of_a_request`). A check that the agent ran itself is known from a kept proof only: an older request then has the ring, and its hint does not say "not checked".
- The last sign is `evidence::Checked`, the word of the bar and of the lists, held by `workline::the_last_sign_is_the_word_of_the_state`.
- A return puts out what was asked after its point, a return that is undone lights it again (`line_of_work/undone.rs`). A point belongs to the message within 15 s of it, as in `cockpit/back.rs`.
- `workline::WorkLine` stands in the shell above the chat, not in it: pointing at the line draws the line and leaves the kept chat alone (`workline::pointing_at_the_line_does_not_draw_the_chat`). Its stop for the keyboard and the screen reader is in the chat, so that Tab comes to it between the head and the feed.
- The hour of a commit made with the button comes from git by its hash (`ade_git::commits_named`).
- **The price** with the door open, run 51930394514: a chat costs +1.8 % of the instructions and Home +0.4 %, under the 5 % that were set. The measurements without a line were taken out with the shut door, the ones with it stay.
- **Looked at** in pictures of the demo: 1440, 1000 and 880, black and light, ru and en: at work, a red check, a commit, a return, a day of twelve requests, the hint, home, the morning, and a film of leading. Mended after the first look: a second rule under the head while the chat is scrolled, the name too near to the line, a commit that read as a sign of its own, the hint that lay on the request it had led to. The quieter commit of an undone request came after the last pictures.
- What is read from the disk does not take the lines of an edit that was heard live (`line_of_work/happened.rs`).
- **Edits of a request** in the demo come from the edits of its own feed (`stage/git.rs`): the demo has no git points. A real git holds them in `workline::the_edits_of_one_request_stand_beside_the_chat`.
- **A chat that asks in words and rests** waits for you on the line, as the line over the message box and Home say (`Cockpit::asks_at_rest`).
- **Left:** VoiceOver by ear, and a person who speaks Kazakh has not read `words/kk/line.toml`.

**saves**

- Which commit took the work is read from git and the proof, so it survives a restart (`newest_of_the_work` in `cockpit/commits.rs`): from the oldest to the newest, a commit counts when it takes a file of the proof that no earlier one took, when it was there before the proof ended, or when the session is known as its maker. `GitView::earlier` keeps the commits behind the one that is shown where there is no server and no base.
- A commit from the panel is written down as made by the session only when the session had something to commit (`Cockpit::has_work_to_commit`).
- `finish_merging` stages again what belongs to the merge and was written later: files that were settled and files the merge brought. Files of nobody's merge stay out.
- The losses are lines that stand on one side and nowhere on the other, empty ones left out (`editor/losing.rs`). They are weighed once per change of the text.
- Scenes `saves`, `saves-pr`, `parted` and `parted-here` lay a real git project into the temporary folder (`stage/table.rs`); `asks` ends with a question. A script may begin with `# first <name>`: that script runs first in the same folder, so the picture is taken after a restart.
- The rule of "Asks you" was held against 190 answers of our own runs: none was taken for a question by mistake. All of them are runs without a person, and none ended with a question at all.

**commit-with-unsaved-text**

- `Cockpit::to_save_in` holds the unsaved files of a folder together with the `GitView` the person had before the eyes at the press. The files go through the usual save of the editor (`editor/page/saving.rs`). A refusal or a dispute opens the file with its reason, and nothing is committed. `git_act_on_saved` then replaces only the saved files in that view, so a change an agent makes in the meantime is still left out of the commit. A file that was staged whole, or settled in the merge, is staged again.
- A file belongs to the deepest git root that holds it, so a worktree inside a project does not count as the project.
- `Store::last_edits` gives the last edit of every file by session. `Cockpit::learns_the_edits` asks it once for each session of a shared folder, when git has been read there. Before that only the history of an opened session told of its edits.
- The folder of a session whose agent was let go is followed by git like any other.

**second-day**

- Whether an answer asks is read from the text, without a model (`signal/question.rs`): the last text of the turn ends with a question mark, quotes, brackets and marks of Markdown may follow it, and it stands outside of code and of a quotation. The question must be the last thing of the turn: work done after it asks nobody.
- After edits whose checks passed the word stays "Ready": "Done. Anything else?" is courtesy. After edits nobody checked the question wins, for there "Finished, not checked" says less than "Asks you". What this may get wrong: a project without checks and an agent that always ends with a courteous question.
- It is amber and stands among those that wait, for a person has to answer. It makes no sound of its own: the end of the turn was told already, and nobody is held up by a card.
- The tree follows what is shown (`Cockpit::root_of_the_files`): a session or its variants show the copy, the code shows the folder that holds the file in front, every other page shows the project. The marks of git in the tree are those of the folder shown, no longer those of the last session.
- What was merged is brought in by a step forward only (`ade_git::take_in`, `merge --ff-only`): the folder must stand on the base branch, with nothing loose and no commits of its own. Whether it lags is asked of the server once for a merged pull request of the session that is shown, in the background. The button stands in the chat, for the road and the panel belong to others in this train.

**home-and-the-day**

- The cockpit waits up to 3 s for the proof of a turn that edited or ran something (`cockpit/settling.rs`); the bridge takes 400 ms plus the time of git.
- A copy of an idle session is never handed over: its agent may still sit in that folder. The pool gets one more place instead, up to four of them.

**hints-and-pictures**

- B-13: `scripts/feature.sh <name or number>` takes one picture of one feature of the map, from `scripts/shots/map/`. The code features stand on a throwaway project made by `scripts/shots/ground/shop.sh` and opened through `USTA_DRIVER_FOLDER`; no new demo scene was needed. Six features have no picture and say why after `No picture:`.
- B-11 and B-14: the hints, the menu item, past versions in the menu of a file and form on save in Settings are in.
- B-11a: `ade_core::wish::fetched` reads the package name from npm, pnpm, yarn, bun, npx, pip, uv, pipx, cargo, go, brew, gem, bundle and pod commands; a command it does not surely read gets no line.

**as-a-person**

- Every release is walked the way a person starts it: `scripts/as-a-person.py` opens the app with its host, gives it a home of its own and pretended `claude`, `gh`, `docker`, `ssh`, `npm` and `pyright-langserver`, lets the pretended agent open the page of the project through the tools of Usta, and waits for each answer in the window. An answer that does not come is printed as `SILENT` with what the window says instead, and the walk is red. It refuses to walk at all when the host does not run: without it the window falls back to its own terminals and everything answers, which is how Docker, the servers and GitHub stayed silent from 0.7.0 to 0.9.0 with green checks.
- `person.yml` runs it on branches `person/**`, by hand, and on a tag: `dmg.yml` and `finish.sh` publish nothing on a commit without a green walk.
- What the walk found on its first day: where the login keychain does not open, `Page.navigate` never answered and the page stayed white. `Services` is in the palette only after Preview was open once, because `look_for_services` looks for a compose file only then.
- `scripts/update-trial.py` still opens Usta without its host: only `ade-ui` lies in its bundle.

**What the reviews changed**

- Two independent reviews read the whole of 0.11.0: one major finding (`take_in` replaced an ignored file of the person) and six medium ones, all repaired with a red test before; the second look found none that is major.
- `take_in` asks `hidden::refuse_early` as the two merges do, and its own merge runs with `--no-overwrite-ignore`: git honours that key for a fast-forward, so a file that appears after the look is refused too. A three-way merge ignores the key: `join` holds the places with `Reserved`, `merge_here` has only the look before it.
- The last sign of the line comes from `signal::Around`, the same facts as the word of the sidebar and of Home (`signal/checked.rs`), and `workline::the_last_sign_is_the_word_of_the_state` holds it against the word that is drawn, in 17 states. The status bar at the bottom speaks of the session: after a question it may still say what the last work came to.
- An install is explained only when every word of the command is on a list (`wish/fetched.rs`): the flags of each program, `echo`, `head`, `tail` and a `cd` inward beside it. Everything else leaves the card without that sentence.
- `scripts/publish.sh` wants a walk of the commit: a green `person` run or `target/walked/<commit>.txt`, which `scripts/as-a-person.py` writes on a clean tree. `green.sh`, `walked.sh` and `release/finish.sh` count only runs of a push or of a hand, never of a pull request.
- What a refused update left beside the app is removed while its lock is still held: a program started in that moment kept a copy of the lock, and the folder stayed.
