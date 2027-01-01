# Usta, history: seen at a glance, 0.6.0 to 0.6.3

Moved out of `docs/PROGRESS.md` on 2027-01-01 as it stood. History: nobody reads this file whole, grep it. Where it says above or below, it speaks of the one file it came from; `docs/PROGRESS.md` → Where the history is names the file of each part. What is open today stands in `docs/PROGRESS.md`.

## Seen at a glance (2026-12-25)

Stage 2 of the new plan, version 0.6.0 (criteria L, S and U): what happens is seen in one look, and the window comes alive. Released piece by piece, as the owner asked; the update inside Usta, the proof after a turn, the search in all talks and the languages follow.

### Home (S-03)

- `home/stand.rs`: the one sentence of Home, counted from the same rows that stand below it. `home/sections.rs`: which rows and headings stand, `home/row.rs`: a row, `home/flow.rs`: their motion.
- A section of Home follows the sign of the row (`HomeKey::told_by`), not the size of what is not committed: `Ready` is "Ready", `Answered`, `Stopped`, `NotStarted` and `Paused` are "At rest". Work that Claude committed itself is ready too; of three talks in one folder only the one that edited is.
- "Review" and the size of a change stand only where there are files to look at and the change is the session's own: it has a worktree, or it has edited a file, or nobody else works in the folder. The size is still that of the folder.
- A session that waits for the limit to reset does not work: "Waiting for the limit, until 14:00", at rest on Home and under its project in the sidebar.
- Who works without a plan is told by the last request (`Turns::last_request`), never by the first one; when it repeats the name, the row says what is being done.
- `Line::proof` is what Home says of a finished session ("Tests passed", "Not checked", "2 steps left"); the proof of S-08 takes its place when it reaches the window. `Line::shorter` is said when a line does not fit: "2 agents at work" instead of two names.
- A new prompt drops the finished steps of the last plan (`leave_the_plan_behind`), so the count begins anew.
- `names::Script` measures a text in a size and a weight; `plural::spelled` speaks of tasks in Russian: одна, две, три.
- The folder `home/` is struck from `not-words.txt`.
- `signal/line.rs`: a turn that edited files is `Ready` even when steps are left ("2 steps left"); a turn that changed nothing stays `Answered` ("Answered, 1 step left").
- `Cockpit::has_edited` answers `None` until the talk of a session is read. The size of a change of a folder that several sessions share stands only beside who is known to have made it, so after a restart it is not shown until the talk is read.

### What a request says (S-06)

- `Wish::asked(tool, detail, asked)` is the one way from a request to its words; the four places that had their own are gone.
- `TracePayload::Question` carries `about`, the explanations of the options; an old row without them reads as before.
- The words of the cards are in the catalogue (`cards.toml`). What the bridge wrote in English (notes, lasting rules) is recalled by the English template and said in the tongue of the window (`cards/worded.rs`); a sentence it does not know stays as it is.
- `Wish` keeps the count of each act (`Count::{Unsaid, Many, Known}`), different names in one command are counted once; an old row without counts reads as before. `Act::FINAL` is the list of what cannot be undone.
- Without a wish from the bridge a card reads the text it shows (`asked.text`), not the short line.
- The demo has the scene `permission-delete`.

### Looks (L-02, L-03)

- Six looks: Black (as before), Graphite, High contrast, Light, Kiiz, Dala. Each is one file in `crates/ade-ui/src/look/ready/`; `look::ready()` gives them, `look::follow(&prefs.look, cx)` puts on the one that is chosen. Settings, Look: Theme, or As in macOS with By day and By night.
- A look reaches what is open: `Look` is a global, lists forget their heights, terminals take the new palette (`Terminal::set_palette`).
- A terminal of a light look has a least contrast (`[terminal] least_contrast`): a colour that a program chose for a black ground is moved towards black until it reads. Black has none, so nothing is moved there. Lines and blocks that fill their cell keep their colour.
- Contrast is held for every ready look by the tests in `contrast.rs`: words, code on the page and on both bands of a diff, the signs of a diff, the terminal, words on an unlit phone. Amber is 3:1 on light grounds and 4.5:1 on dark ones: on light it is a dot and a line; a word in amber is `fill::waiting_word`.
- A word that a program puts on a filled row of the terminal, where it would be lost, is brought to 7:1.
- `USTA_LOOK=light` puts a look on in a driven debug build. `USTA_MEASURED_LOOK=light` does the same for the windows of the tests, for frame times: `USTA_MEASURED_LOOK=light cargo test -p ade-ui --release --test perf -- --ignored`.
- Dim text of a terminal steps back towards a light ground; on a dark one it is two thirds, as before.
- A picture that an agent drew wears the look: greys follow the ladder of its roles, turquoise, amber, red, green and the colours of charts become its own (`look/picture.rs`, `Picture::tinted`). A picture with any other colour stays as it was drawn, in a light look on a black plate. The same holds for the large view and for the saved file. Black repaints nothing.
- `[drawn] note` is the ink of words in such a picture; High contrast has white there. `[ink] at_rest` can be set by hand, the light looks do.
- Words on an unlit phone are light in every look (`fill::on_bezel`). Logos are repainted for light grounds in `look/logo.rs`.
- What gives way in a narrow panel: the folder of a file goes, the branch and the buttons under a phone take a second row.
- An unknown field inside `look` in settings.json is written back.

### Russian, the update, search, proof (0.6.1)

**look-russian**

- `tongue::Spoken` is the global that tells a change of tongue. A field that is born with a hint is made by `tongue::field`, it follows by itself. The cockpit tells Team anew from the chat (`Teams::says_it_anew`), closes git notes that only tell and says the faults again.
- A step of a team that the chat has already let go keeps the tongue it was told in until the next start.
- The privacy questions of macOS come from `assets/tongues/<code>.lproj/InfoPlist.strings`, a test holds them equal to the keys of `info-plist.sh`.

**feather-path**

- The new crate `ade-release` holds the whole path without GPUI: the offer in the answer of GitHub, the download, the proofs, the copy beside the app, the exchange and the way back. `ade-ui/src/release/` shows it and asks.
- Only the tag, the size and the hash are taken from the answer. The address of the image is made by Usta, the redirects may only be https. An older or the same version is refused before the download, and once more by the `Info.plist` inside.
- The order: `curl` into a folder of Usta, SHA-256 against `assets[].digest`, the image read-only and not browsable, `ditto` into `.Usta.app.update` beside the app, then the proof of the COPY: `codesign --verify --strict --deep` with the requirement of team `PLMP6KGXR8` and `dev.usta.app`, and `=notarized`. Nothing out of the image runs before that. Right before the exchange the copy is proven again, with the code hash it had the first time, so a copy that was changed in between is not put in place.
- The old Usta starts itself once more with `--finish-update`, which waits for the old process to end, exchanges both folders in one step (`renamex_np`, `RENAME_SWAP`) and opens the new one. The old one is kept until the new one has opened its store. When she does not come, the folders are exchanged back and the old one says Did not start.
- A broken download goes on where it was.
- `release_opened` in the layout file became `release_later`: a click no longer hides a version nobody has installed.
- `scripts/update-trial.py` walks the real path with a real window (the driver, no picture on the screen): two builds of one program, an own web server, an own folder. It checks the download with its cancel, a damaged file, a broken connection, a folder without rights, a wrong signature, a new version that does not start, and the good one, and takes a picture of each state at three sizes. The workflow `update` runs it on GitHub when the path changes, signed by a certificate made for the run (`scripts/trial-certificate.sh`), in English and in Russian.
- Only a build with the driver can be told another web server or another signer (`USTA_DRIVER_UPDATES`, `USTA_DRIVER_TEAM`). A release build knows GitHub and the team of Usta, nothing else.
- What only a real install shows: the proof of Apple (`=notarized`) on a released image, `open -n` of an app in /Applications, and whether macOS asks about App Management.
- The host of the agents (`USTA_HOST=1`) is not known to the restart yet: a terminal that lives there is counted as one that stops.
- Known: a restart asks about agents that work or wait for an answer, because they live in the window until the host does.

**feather-look**

- `crates/ade-ui/src/feather/`: `seed.rs` turns the tag into traits (FNV-1a 64, SplitMix64, never `DefaultHasher`, whose result may change with Rust), `shape.rs` into outlines, `mod.rs` paints them. The numbers are held against those of the drawing program (`0.6.0`: seed `cbb2b5b0f058b1c9`, 11 barbs, slope 0.165656). Two builds in a row never share a pattern.
- Differs from the drawing program: a side with two notches shows both, the program lost the first.
- `release/flight.rs`: the fall is a function of the time that passed and is tested against its table (2 pt, 2 degrees). `release_flown` in the layout file keeps it to one fall for a version.
- `release/frame.rs`: only the edges move, the content stands. The new window begins with the first picture it draws, not with the start of the program, and only when the update has just put it in place.
- With Reduce motion nothing falls, folds or waves; the share of the download still shows.

**feather-news**

- `crates/ade-ui/src/news/`: a film is data (`clips/*.json`: shapes, keys, one clock) painted by code, no picture and nothing from the network. It plays twice and rests, a click plays it again, with Reduce motion the last picture stands at once. Words are never inside a film.
- `release_seen` in the layout file keeps it to one time. A first install has no news. Somebody who comes from a version without this field (0.6.0 or older) sees what came after 0.5.2.
- Before every release: a line in `about/versions.rs` with the tag, the day and up to three lines, and up to three films in `news/told.rs`. The line of 0.6.0 is written as `0.6.0-beta.30`; if it went out under another number, change it, or its feather is not the one people saw.

**feather-sounds**

- `crates/ade-ui/src/sounds/`: `tone.rs` computes the samples (sines with their decay, 44.1 kHz, 16 bit, mono, -25 dB on average, never over -12), no foreign file. The tests hold loudness, silence at both ends, the notes and the form of the file.
- What comes within 1.5 s is one sound, the most important: waits, stopped, won, ready.
- With Usta in front the sound is played by Usta (`NSSound`). Behind another program it goes to macOS as a notification that holds only a sound, so Focus and the settings of the person decide. The files for that are written into the bundle by Usta herself (`--write-sounds <folder>`, called by `bundle-macos.sh`).
- `Sound::Victory` is there and nobody rings it yet: the occasions belong to L-09.
- Known: whether macOS plays a notification without words, and how it behaves in Focus, was not tried on a real install. If it stays silent, only the sound behind another program is missing.
- Ears are needed: Settings, System, Listen.

**feather-firm**

What two reviews of the update found, all of it repaired:

- **Who proves that the new version stands.** The mark of the exchange (`replaced`) holds the version it was made for, and only that version may answer it. It answers after five seconds with its history open, also when the history opened at the second try, or when it is quit like any other day. Only a version that dies without either gives the place back.
- **Who may clean.** The copy beside the app is held (`flock` on the folder) by whoever needs it: the window that is ready to restart, then the last step. Nobody else removes it, a second Usta with other data neither. The last step also holds `usta.lock`, so an old Usta opened from the Dock in between cannot get in the way.
- **Why it came back.** `came-back` holds the kind of the fault and its folder. The old version shows it in the row, as a notice when the history is shut, and writes it into the log. A refusal of macOS (App Management) has its own words and a button that opens the settings.
- **The old version is known again before it returns**: its code hash is taken before the exchange.
- **The image itself is proven before macOS opens it** (`Usta.dmg` signed by the team and notarized), for both ways. For an installation by hand it gets the note of a download (`com.apple.quarantine`), and its hash is compared once more before Open.
- A place of the copy that cannot be cleared stops the update. A disk that cannot exchange two folders at once is asked first (FAT32 says yes and destroys).
- A published file macOS cannot open is no longer called damaged.
- Known: a Mac that is switched off in the minute between the exchange and the first five seconds of a new version that does not start is left with that version, the old one lies hidden beside it.

**sight-search-screen**

- `command_palette/talks.rs` asks `Cockpit::find_spoken` 120 ms after the last letter; the answer comes from the store in the background. What takes longer than 300 ms is said: "Searching…".
- `Cockpit::reach_place` keeps where the person is bound for until the talk is read. `session/found.rs` goes there: a page is read when the place is above the loaded ones; an event that is not drawn leads to the row before it.
- `shell/way_back.rs` hears Escape before the composer does, so that it does not stop the agent. Any other key but moving around, a click, or another session forgets the way back.
- Nothing found: the word is tried as typed on the other keyboard.

**sight-search**

- Schema 13: `heard_events` and the FTS5 table `heard_words` (without content: the index holds no text of its own), `sessions.heard`. `store/spoken/`: `told` (what of an event is heard, in English, Russian and Kazakh), `sought` (the typed words and their stems), `index`, `find`, `excerpt`.
- An event is heard in the transaction that keeps it. Talks from before schema 13 are read in the background by `storage/listens.rs`: a page of 100 events, 50 ms of rest, the newest talk first, nothing while Usta quits. `Store::hears_everything` says whether it is done.
- `Store::find_spoken(typed, most)` gives one place for each session: words of the talk before steps, then the newest.
- Letters are compared without case and without the dots of "ё"; the ending is cut in three languages, so "серверы" finds "сервере".
- Measured in release (`spoken_weight`, ignored tests). A real store of 10 MB: 2 183 events heard in 0.34 s, the slowest page 25 ms, a search 1 to 4 ms, the file grew by a tenth. A made up store of 100 000 events: 28 to 48 ms for a word that stands everywhere, under 4 ms for a rare one.

**sight-away**

- `cockpit/away.rs`: an absence begins when the window goes to the back or Usta is closed (`left_at` in `layout.json`) and counts from ten minutes on. News are sessions that came to rest within it and are not seen (`TaskSession::has_news`).
- Opening a session, Review and "Mark all as seen" set `seen_at`; it outlives a restart.
- `home/away.rs` fixes the list when Home opens or the person comes back, so a row never leaves under the hand: what was seen turns quiet and goes to Ready when Home opens again.
- A session at rest shows how long ago it came to rest, not when something about it last changed.

**sight-home-allow**

- `home/wants.rs`: `Grant` stands only for a command with nothing hidden, without notes, not moved to the terminal and not `Weight::Final`; `home/ask.rs` also wants the cut to eight lines to hide nothing.
- `home/answering.rs` sends every answer of Home: once for a card, after 300 ms of rest. Allow and the numbers also want the whole card in sight; a press on Allow of a card that is scrolled away brings it back first.
- Home takes the keyboard when it opens, unless a dialog is open or the keyboard stands in the sidebar.

**sight-proof**

- `Proof::evidence()` makes the line and its tone; green only when `is_proven()`. The worst wins: failed, could not check, not checked, passed.
- `ProvenCheck.ended` and `TracePayload::Gate.ended` (`Ended`) keep how a check ended: a check that did not start, ran out of time, had no time left or was stopped is no longer called failed. An old row without it reads as before.
- The window hears `BusEvent::Proof` and, after a restart or when git sees a change, reads the last proof from the file the bridge writes (`ade_bridge::latest_proof`). No table was added. A file touched after the proof makes it outdated.

**sight-signs**

- `berkut/`: `reads.rs`, `checks.rs` and `asks.rs` draw the new states, `small.rs` the signs of a list, `turn.rs` how one state gives way to another. `Mood::at_rest` is what Reduce motion shows, so the state is read from the form without any motion.
- `session/life.rs` keeps the state of the sign by session; how full the head is comes from the approved checks of the project, a check of the agent itself fills nothing.

**sight-plan**

- `cards/steps.rs` finds the numbered steps of a plan (a list or numbered headings), with the numbers that are drawn. `cards/notes.rs` holds what is written under them. The field stands inside the text: a fence with a name made of the card's id is put under the step and drawn as the field, so a plan can never bring such a fence of its own.
- The words go with Deny (`Held::words`): the notes in the order of the steps, then what is written in Reply.

**look-words-crates**

- What the board and the devices write stays English in their code. `ade_words::again(text)` says such a sentence in the tongue of the window: it recalls it by the patterns of `words/heard.toml`. The window hears a run once, in `board/heard.rs`, and gives the agent the run as it was written.
- A test looks for every pattern of `heard.toml` in the sources of `ade-board`, `ade-devices` and `ade-mcp`, so a changed sentence cannot fall back to English in silence. The board's own unit tests listen to their sentences in Russian.
- Still English for a person: the HTML report of a run, errors of `git` under "Details", reasons why a file of scenarios or `config.toml` cannot be read, the last words of a check that ran out of time.

**look-words-last**

- The catalogue now holds the chat, the right panel, the head of the window, its buttons, troubles, readiness, about, publish, quit, projects, cockpit, project, the digest line of a chat ("Edited 1 file, ran 1 command"), the verbs of tools, the names of modes, efforts and statuses, and the first tasks. Nothing of `ade-ui` stands outside any more. Outside are `ade-board`, `ade-bridge`, `ade-devices`, `ade-draw`, `ade-git`, `ade-project` and one text of `ade-core`.
- What is written stays English, what is shown speaks: the bridge, the board and the demo say a deed inside `said_in(Tongue::English, ..)`, because the database is read back by its English (`deeds::recalled`). `deeds::written_step` is the written form of `deeds::told_step`.
- The title "New session" is stored and compared, so it stays English in the store. `TaskSession::shown_title` is what a person sees.
- A first task is known in every tongue it can be offered in, so the hint disappears whatever language the person sends it in.

**merge-asks-again**

- 2026-12-25. **A check may hide the merge while it runs, a person's hand stops it** (`ade-git/src/quiet.rs`, `join/gate.sh`). Many `pre-merge-commit` checks stash everything, test and pop it again; git lets such a merge through, Usta called it disturbed every time. The danger is the end of such a check: its `git reset --hard` writes over whatever a person did in the folder meanwhile. So the rule is: in doubt the merge is stopped and the files stay as they are.
  - **While the check has a stash of its own** (`refs/stash` is another one than when the merge began), Usta asks of every new index who wrote it. Git runs our `post-index-change` after each write of the check, and the gate notes the file (`usta/gate/own`, the inode). An index the check wrote is the check's business. Any other stops the merge at once, also when only some of the files were put back (`git checkout HEAD -- .` leaves the new ones). Excepted is an index with the same content: an editor that looks refreshes it.
  - **The mark of the check covers nobody else.** A check that writes the index all the time (`git add` of every file, `git status`) put its mark on an index in which a person had already put the files back. So the content is asked too: when a file the merge brought is as before the merge again, the log of HEAD has to say "merge …" since the merge last stood whole. A `git stash` or `git reset --hard` of the check writes that word, `git restore` and `git checkout HEAD -- .` write none. Without it the merge is stopped.
  - The gits of the check that run when Usta first sees such an index have 3 s to end and say so; those that start later are not waited for.
  - **A person's `git reset` is final** (the log of HEAD says "reset: …", a check says "merge …"), also when the check gives the merge back before Usta looks.
  - Without a stash of its own a check may hide nothing, as before. In `prepare-commit-msg` and `commit-msg` git itself fails after a stash, because it takes `MERGE_HEAD` away. A check like lint-staged passes in all three. `checks_that_stash.rs` compares each with what `git merge` does.
- **A question git could not answer decides nothing.** When `git merge-base` or `git diff-index` could not be started on a loaded Mac, that counted as "the merge has not come", and a finished merge was stopped in its `post-merge` hook. Now Usta asks again at the next look.
- **Repeats under load run on GitHub** (`scripts/load.sh`, `load.yml`): so many copies of chosen tests at once beside two `yes` for each core, some rounds, and a count of what passed, what failed and which processes the tests left behind. Until the file is on beta GitHub starts it only for a push to a branch `load/**`; after that "Run workflow" takes the crate, the copies, the rounds and the tests.

**sight-away-firm**

- `Wish::may_be_allowed_beside_the_chat` is the one rule for Allow outside the chat: the command was read (`is_unread`) and nothing in it is final.
- `veil/secrets.rs`: `hides_a_key` looks at one part of an address or a path, `is_a_key_with_slashes` at a whole word, `length_of_a_phrase` knows names of two words. A search no longer cuts a line at 4 KB.
- `store/spoken/forget.rs`: FTS5 keeps the words of a deleted row until its segments are merged. `Store::deletions` wakes `storage/listens.rs`, which merges 64 pages at a time; what a quit left behind is merged after the next start. Pages the merge frees keep their bytes until they are used again or the file is packed.
- Older talks are read at most 100 events or 256 KB at a time.
- The keyboard of Home is `Cockpit::page_focus`; a chat that opens takes it over.

**sight-proof-firm**

- `proof/reach.rs` reads how much a run takes: anything it does not know counts as a part. A folder of the project is a part too (`place.rs` follows the shell from command to command). `standing.rs` decides what holds, what is stale and what answers for what: only the same runner in the same folder, or the project's own check called tests.
- A check of the project is taken by its name: if "tests" of a project runs one package, that is what the project calls its tests.
- The proof keeps the commit of the end of its turn (`head`), `ade_git::paths_since` names what came after it. A change that was seen once is written into the proof.
- `cargo test` in a workspace whose root is a package itself runs only that package, and nothing in the command says so: it still counts as the whole.
- The code of a failed command is read from what Claude Code says ("Exit code 127").

### 0.6.2: two chats side by side, 2026-12-25

**sight-beside**

- `cockpit/pair.rs`: `selected` is still the active session, so everything that asked for the open one asks for the active one. `Pair` holds the other, which half is active, the share of the left column and what `layout.json` remembers (`beside`).
- `session/pair.rs`: the front `SessionView` never changes: it holds the message box, the drafts, the queue and the files. The second view only shows. When a column becomes active the two trade their feeds, so the scroll stays and nothing typed can reach the quiet one.
- A cover lies over the quiet column: the first click only makes it active, the wheel still scrolls it. Focus that comes there with Tab makes it active too.
- `cockpit/frame.rs`: what gives way first follows from what was asked for last (`Lead`). Two sessions take 440 each.

**sight-panel-window**

- `shell/apart.rs`: the window has a `Panel` of its own; what was written there (a commit message, a comment) and which files were seen are handed over both ways (`panel/apart.rs`).
- While it is apart `Cockpit::panel_shown` is true and the main window keeps no room for it. Whoever wants to show the panel emits `PanelWanted`.
- A terminal hears its focus in the window it stands in (`TerminalView::stands_in`).
- `layout.json` keeps the place of the window (`panel_window`); it opens again with Usta. If its screen is gone it opens in the middle.

**sight-next**

- `Foot::of(&GitView, ..)` in `panel/changes/next.rs` is the one decision: the line, the next step and the others. `steps.rs` draws them. While a step answers ("Committing", "Committed") its button stays, then the next step comes.
- A branch counts as sent only on a copy of its own, `origin/<branch>`: a new worktree that follows `origin/main` has nothing to push.
- `GitAction::Get` brings the newer commits in and does nothing after it.
- `ade_git::discard_every` stops at the first file that changed since the look and puts the others back. `begin_branch` makes a branch and stands on it with the edits.
- `cockpit/review/perform.rs` holds what each action does, its words are in `words/git.toml`.

**sight-files**

- The list is a part of the first row of `Shelf` and scrolls away with it. Its height is counted, not measured (`index::height`), so the first file can be led to under it.

**sight-rest**

- `SessionView::leads` says that the main action is in the chat: an open card, a notice with a repair, or a draft. `Panel` keeps it as `chat_leads`; `Panel::leads` adds a comment with words and an agent at work. `Words::first(leads, ..)` draws the filled or the neutral block. In the feed only the last card that waits is filled, in the quiet column none; the card of the Team tab leads while the chat shows no card. Test `one_filled`: every scene, three tabs, with and without a draft.
- `Cockpit::panel_session` is the session of the panel: the pinned one while the panel is apart, else the active one. Everything in `panel/`, `team/` and the surfaces of Preview asks for it. `in_use` keeps its history and its git alive. Whoever asks for the panel by a command (`reveal_panel`) lets go of the pin. The place is kept as `panel_stays_with` in `layout.json`.
- An action with a known session keeps the panel on it (`show_panel_of`, `reveal_panel_of`): Run, Setup, git in the terminal, Open terminal, a file named by the Team tab. In the panel's window the keys of the tabs, of the terminal and of Run act in its own session (`PanelWindow`). `PanelWanted::types` gives the keyboard to the terminal in the window where it stands.
- A draft that is offered to a session that is not open goes to its kept words at once (`SessionView::takes_in`), so it is there after a restart too.
- `ade_git::discard_every` answers with `Stopped { error, left }`: `left` is what could not be put back, as a patch of its own.
- Spending: a session that was in the store before migration 14 has the mark -1 and begins with its first total uncounted; every other first total counts. After `/clear` Claude Code begins from nothing, `cleared_at` tells it. Whether `--resume` begins anew is not documented.
- `PRAGMA secure_delete` is on for every connection of the store. `FAST` was not enough: it leaves freed pages as they were. FTS5 refuses its own `secure-delete` for a table with `contentless_delete`, so the words leave the index by our merge (`forget_the_deleted`), and the pages it frees are zeroed. Copies of the history that were made before an update keep what was deleted after them.
- `glass/passing.rs`: the old picture goes in 60 ms, the contour travels 430, the new picture comes from the 90th for 240.
- `signal/closing.rs` remembers per session whether it waited, so a row that changes its place still closes its circle.
- Scenes `home-away` and `win`; a scene has a store in memory, so search in talks and Usage work in the demo (`stage/memory.rs`).
- `tests/perf/pair.rs` measures two chats beside each other.

**sight-usage**

- The store keeps what each session adds to its cost, by day and model (`spending`, `spending_totals`, schema 14). It counts from the day of the update on: what an older session cost before is not known by day. A deleted session leaves only its sum.
- The parts always make the whole to the cent, what is not shown or not known any more is "Other".

**sight-wing**

- `Timeline::recovered` tells the check that was red and is green, while no other check is red. A goal that is reached is not heard yet: Claude Code tells Usta nothing about it. A merged PR waits for the servers.
- The wing is played once for a check, when the window is in front, within ten minutes. In a chat narrower than 620 there is no room left of the eagle: only the words come.

**look-own**

- `look/shade.rs` counts in OKLCH and moves an ink away from its ground until it reads. `look/pairs.rs` holds the least contrasts, the tests read the same numbers. `look/accent.rs` dyes a look with an accent. A colour closer than 25° to amber or red is refused, it means something else.
- `look/own.rs` reads a theme file, `look/write.rs` writes one, `look/shelf.rs` keeps `themes/*.toml` beside `settings.json`. Files are read at start and each time the window comes to the front. The id of such a theme is `own:<file>`.
- `look/font.rs`: a font is kept by a plain name (`system`, `New York`, `monospaced` or a family). macOS has no family called New York, it is `.AppleSystemUIFontSerif`. Avenir Next and Trebuchet MS are not offered, they lack the Kazakh letters.
- Unlike the paper, there is no `.last.toml`: a theme that broke while Usta was closed starts from black, or from the light one of the day.

**look-pace**

- `at(32.).breathes(28., 36.)` is a size that follows the density, `at(32.)` does not. `sheet::half()` and `sheet::chapter()` are the air of the chat. `USTA_DENSITY=tight|roomy` shows a density to the driver.

**night-veil**

- 2026-12-25. **A veil over the bus** (`ade-core/src/veil/{values,over}.rs`, `ade-bridge/src/engine/hushed.rs`). Every event passes it before anybody hears it, so the window, the store and the phone get the same hidden text.
  - Hidden are the values of the private files of the folder (`is_private`, now in `ade-core`), keys that show by their beginning (`ghp_`, `sk-`, …), keys of a server between BEGIN and END, and a name with a password in an address.
  - What a tool reads from a private file or writes into it is not told at all, only that it did and how many lines changed.
  - The values are read into memory when Usta meets the folder, again with every message, and before the event of a tool that names a private file is told. They are written nowhere, a print of them shows only their number.
  - Ordinary values stay readable: under eight letters, addresses of this Mac, folders, names of environments, words without a digit whose name does not say it is a secret.
  - The answers of the person go to the agent as they are.

**night-ports**

- 2026-12-25. **Every worktree has ten ports of its own** in 42000–48999 (`ade-git/src/ports.rs`, table `copy_ports`). The block is bound to the folder of the worktree and stays with it; a worktree that is gone gives it back at the next hand-out or cleaning.
  - The agent, Run and Setup of a worktree get `USTA_PORT`, `USTA_PORTS` and `PORT`. The project folder gets none of them, and a Usta started from a worktree does not hand its own on.
  - Before each Run the first port is asked on 127.0.0.1 and ::1. A server of the same session that was just stopped has 2 s to let go. If somebody else has the port, the worktree moves to the next free block, and the preview says so until the next run.
  - **The address of the preview:** what the server of this session said while it runs, else `run.preview` with the port of the worktree. An address on another host stays as it is. What an ended server had said is forgotten in a worktree, so nobody's page on 5173 shows there.
  - Vite, Astro and Angular do not read `PORT`. The suggested command tells them: `npm run dev -- --port ${USTA_PORT:-5173}`. A project that sets its own port, starts several programs, or a Mac whose shell is fish gets the command as before. Commands that were approved already are not touched.

**night-env**

- 2026-12-25. **The window about files that stay** (`cockpit/slots/along.rs`, `session/along.rs`). Git ignores `.env`, so a new worktree has none. Usta says so once for a project, above the message field of its first new worktree, with the names and never the contents.
  - "Bring them along" writes `.worktreeinclude` with these names, each one anchored to its place, and puts the files into this worktree at once (`Pool::brings_along`). A list that is there already is never touched. The person commits it.
  - "Not needed" is kept for the project on this Mac (`files-left/<project>` beside the approvals) and nobody asks again. The page of the project, tab Worktrees, still offers the files.
  - Files of a list that did not come (too big without APFS clones, a link out of the project, changed in the worktree) are named in the same place with the reason.
- Nothing is asked in a project that has the list, and nothing when no private file is ignored.

**sight-chat**

- `crew/order.rs` puts the members in the order of the tree, the indent (`depth_of`) already spoke of it.
- `GitError::NoFolder` parts a folder that is gone from a folder without git: Commits offered "Set up git" for a project that was moved, now it offers to find the folder.
- `crew/sight.rs`: while the list of agents opens, the chat goes up with it, until the list ends 12 over the foot or its head stands on top.

**release-062-headline**

- 2026-12-25. **Linux compiles for the Mac.** `compile.yml` runs clippy of the whole program for `aarch64-apple-darwin` on `ubuntu-latest` (`scripts/for-the-mac.sh` stands in for the C compiler and the Metal shaders, which clippy never links): 20 to 60 s, no queue for a Mac. A commit that begins `compile: ` is only compiled; any other also runs the tests of what it touches on the Macs. A release asks `scripts/green.sh` for a run in which lint, crates and window all passed.
- A version has a headline of at most 24 letters in English and Russian in `scripts/release/headlines.txt`; `notes.sh` puts it into the page of the release as a comment, and the row of an update shows it (`Offer::headlines_in`). A test asks for the headline of the version in `Cargo.toml`.

**bridge-frozen**

- 2026-12-25. **A frozen Usta refuses as a busy one does** (`ade-bridge/src/forwarder.rs`, words in `refusals.rs`). It takes the connection and says nothing, not even to `/alive`: `PreToolUse` is refused for a minute, then let go for 30 s at a time as before. An agent of the host is refused without an end, and the mark `endpoint.stalled` does not let it by. A status line, a kept file or a start of a session that meets a frozen Usta leaves a mark of its own, `endpoint.frozen`: it spares them the next 30 s and silences no guard.
- Waiting longer is no way out: a guard has 10 s in the settings of Claude Code, and Claude Code runs the call when a hook is late.
- An answer of the bridge ends the rest of every hook that gave up before it, and rests that overlap are one line in the journal (`ade-bridge/src/rested.rs`). Seen in the four-hour soak: eight lines for one stop, which fell on the seconds `vmmap` and `heap` looked at Usta.

**editor-told**

- 2026-12-25. **Every saved line that is gone is told (C-05).** The race failed once on a slow Mac of GitHub: "nobody told of theirs 0". Its seed gives the whole story: the agent wrote a line at the end of the file that the save was just exchanging, it came to the person a moment later (`Taken::late`) and was saved with the next save; then the agent wrote over it what it had read before that save. In that run the answer did name both places, only the race did not listen. But when the agent's line stands in the same place, the answer was silent for every file but a private one.
- `Basis::meets` names every place now whose saved lines are gone (`Overwritten::places`), and says of each whether it is what it was before the save (`is_as_before`): then the agent surely wrote from an old copy. Otherwise he may as well have rewritten the lines on purpose; that deserves a quieter word on the screen, not silence.
- The race asks for it: in the lanes with an open tab every line that left the screen, of the person or of the agent, has to be named.

**host-changes**

- 2026-12-25. **The window says what changes in a session (for step 7 of N-01).** Nine places in the cockpit copied a whole `TaskSession`, changed a field and published the copy. They now go through `Cockpit::change(id, SessionChange)`, a small list of what a window may change: how it settled, a note, a trouble that is over, mode, effort, model, branch and diff, folder. Nothing looks different: the window still applies it at once and publishes the session.
- With a host the same change goes over the wire as `BusEvent::Change`, and the host applies it to its own copy. Two sides that write at the same moment then no longer undo each other's fields.

**host-history**

- 2026-12-25. **The window writes through its host (step 7 of N-01, second part).** With `USTA_HOST=1` the window opens the store only to read (`storage/far.rs`); marks, deletions, commits, unsent words and a new history go to the host as `StoreAsk`, everything else as events. `Keeps` (`pen.rs`) is either the own recorder or the link, and the rest of the window does not know which.
- A window sends a copy of a session only once, when it makes the session. After that it asks for a `SessionChange`; the host refuses copies of a session it knows, since it is the only one that publishes them.
- Who reads again waits until the host has written (`Writes::asked_through`): what the window said before is sent first, then the question whether everything is on the disk.
- A history that is shut, damaged or being copied looks the same as before, `history_damage.rs` and `history.rs` run against both.
- The host writes into the journal of its window (F-09).

**host-launch**

- 2026-12-25. **What starts an agent lives in the host's crate (piece 3 of the Night).** `ade_host::launch::Kit` makes the line of a new or a resumed session: the shell, Claude Code's place, the status line, the tools and the compacting. The window makes a kit from its settings and starts agents as before; a kit can be written down, the id of the session is filled in at the start, so the host can start an agent when no window is there. The prompts of an orchestrating session moved along (`docs/HARNESS.md`).
- `ade_host::exit` says why an agent ended, from the code, the signal and its last lines. `ade_host::copies::Yard` prepares a copy of the project: the slot, the branch, the hooks. Both are used by the window today and by the queue next.
- Nothing changes for the person.

**host-leaving**

- 2026-12-25. **Leaving with a choice (step 9 of N-01, N-03).** With a host, ⌘Q counts what goes on: agents at work, agents that wait for the person, other programs. "Leave them working" has the focus and only closes the window, "Stop all and quit" ends every program at the host (SIGHUP, after 3 s SIGKILL) and waits up to 5 s. If nothing is at work, idle agents are stopped without a question, as today. Logging out, restarting and shutting down the Mac ask as before and stop everything.
- A scenario that plays on a device still asks the old question: it needs the window.
- Without a window: `usta-host stop --data <folder>`.
- Not here yet: Usta staying in the Dock without a window, notifications of the host, the sentence about a Mac that stays awake (piece 11), "When I quit" in Settings.
- **While no host is there** (`link/away.rs`): what the person types, and a terminal that was asked for, wait for the next connection, up to 1 MiB. After the third attempt (about a second) the typing is told back, waiting terminals say why, and if the lock says that the host is dead its tabs end at once instead of looking alive. A link that was dropped stops knocking.
- Somebody who scrolled up stays at the same lines when the host sends the whole screen anew; a selection is lost then.
- What a program did not take has two sentences: paste it again, or, over 8 MiB, save it in a file. The words of the host, also those of `usta-host stop`, are in `host.toml`; the command speaks the language of `LANG`.

**host-ledger**

- 2026-12-25. **The host writes the history (step 7 of N-01, first part).** `usta-host run --data <folder> --store <file>` opens the store, updates it if needed, puts to rest every session the last host took along (all of them, not the last 48), writes down what comes over its bus and holds the bridge at a socket. Without `--store` it holds terminals only. The window does not use this yet.
- Everything a window says goes through one clerk, in order: events to the bus, `SessionChange` to the host's own copy of the session, `StoreAsk` (commit, marks, delete, unsent, new folder) to the store with an answer. Typing does not wait for the store.
- `Welcome.ledger` and the frame `Ledger` say whether the history is being opened, open or shut and why. If it is shut, terminals work, writes are refused with the reason.
- Moved to `ade-core`: `rested`, `Tidies`. The host's log is `host/host.log`, emptied at the next start once it is over 1 MiB.
- Tools without a window answer "The Usta window is closed"; the way to the window is the next part.

**host-reopen**

- 2026-12-25. **The next window finds what the last one left running (step 8 of N-01).** The host keeps with every terminal what the window said it is (`Spawn.about`: agent, shell, Run, Setup, Push, with its command and folder) and tells it in `Welcome.terminals`. A new window reads the history, opens these tabs again on the snapshot of the host, and asks the host for the living sessions as they are now: what is not in the store (when the agent was last heard, its mode, its helpers) comes from there.
- Found terminals say `Found`, not `Started`: a session in the middle of a turn stays in the middle of its turn.
- A card that waits at the host waits in the next window too, with its whole command, and it can be answered there. Rows of a living session are not closed when they are read from the store: the host closed the dead ones when it began. If something of a session was heard before its history was read, both are put together.
- An answer the host did not take (it is another host by now, or the card was not shown to this window) brings the card back and says so.
- `far_kill.rs` holds N-02 with real processes: the window is killed with `kill -9` in the middle of a turn, the stand-in agent goes on, asks while nobody looks, and the next window shows the whole turn and answers the card. It is a `sharp_` test and needs `usta-host` beside `ade-ui`.

**host-tools**

- 2026-12-25. **The window lends its tools (step 7 of N-01, third part).** Devices, previews and drawings need a window, the bridge that agents talk to is at the host. The window says `LendTools`, the host asks it with `ToolAsk` and gets `ToolAnswer`; with several windows the last one that came is asked. Without a window a call answers "The Usta window is closed", and a call that waited when the window went is answered the same.
- What a tool did (a step on a device, a drawing, a message) is told to the host as an event of the window; other rows are refused from a window.
- A host that cannot stand up: after three attempts a terminal that waits for it says why, and it is not started later behind the person's back.
- **What happens to the bridge of the host is told in the window.** The host sends `Falls` (frame 78) at the start and at every change, `Link::falls` hands it to `Cockpit::hears`: a socket that was taken away, an agent that is not heard, a time without checks are the same lines as before. A new host starts its count anew, which is not a new fall. If the socket was taken away while no window was there, the host remembers it and tells the next window once; a host that ends before a window comes does not tell it.

**look-words-last-look**

- `segmented_within(room, …)` measures its words: when they do not fit it takes the air between them first, then the figures. The head of the team goes on to a second line, the board of devices keeps only its sign, the buttons under the changes wrap.
- `tests/all/wide_words.rs` walks the chat, the team and the preview through both tongues, 100 to 130 % and three windows.

**night-points**

- 2026-12-25. **Points to go back to know whose the files are** (`ade-git/src/checkpoint/{foresee,mine}.rs`, `ade-bridge/src/engine/keeper.rs`). There is no window yet, this is what it will stand on.
  - `Checkpoints::foresee` tells what a return would do and changes nothing: what becomes as it was, what goes, what comes again, what stays and why (ignored, too large, a repository of its own), whose changes they are, and a mark of the files as they were seen.
  - `go_back_as_seen` refuses when the files changed after the look (`ChangedMeanwhile` with their names) and leaves the files it is told to leave. "Undo" is a return to the point it kept before.
  - Besides the point before each message there is a mark when the agent comes to rest, and one when it goes on by itself. What changed between a rest and the next message is the person's; a file both changed is the person's as a whole. A turn that has no mark at its end says that nobody knows (`knows_mine`).
  - The marks are taken one after another in the order of the session, so a quick next message cannot come before the end of the last turn.
- Points are kept for 30 days, 200 for a session, and as long as the store of a folder is under 1 GiB. Then the oldest go.

**program**

- 2026-12-25. **Programs of others are run from one place.** `Program`, `find_program` and `Leash` moved from `ade-devices` to `ade-core::program`; `ade-devices` turns their errors into its own and behaves as before, except that a limit now ends the whole process group and not only the program itself. `Program::ask` gives the exit code and both voices, `asked` turns a failure into `Lack`: what is missing, and `Lack::remedy`, what can be pressed. `unattended` closes every way to ask a person (closed input, a session without a terminal, `GH_PROMPT_DISABLED` and its like), `as_in_the_terminal` starts the program through the login shell, so that a `GH_TOKEN` that only stands in `.zshrc` reaches `gh` without Usta reading it. An answer is bounded (64 MB, `at_most`): a flood ends at its bound, not at the time limit.
- `crates/ade-core/tests/shared/pretend.rs` is the one stand-in for `gh`, `glab`, `docker`, `claude`, `lsof` and `ssh` in tests: it answers in turn, stays silent, hangs, floods, and writes down every call. A call that would show a key, remove something or merge past the rules fails the test by itself (`Called::is_forbidden`).

**after the train**

- 2026-12-25. **A message after Stop stuck to the stopped one.** Seen on Claude Code 2.1.358: Escape right after a message puts its words back into the line of Claude, and what is pasted next goes on right behind them. Before a message that follows a stop Usta sends Ctrl+U, two for every line the last message takes at 40 columns (`clears_what_was_given_back`): each deletes one line on the screen or the break before it, and an empty line does not mind. Tried live: three lines, one long wrapped line, an empty line, and all of it in one write with the paste.
- 2026-12-25. **Secrets beside a key, in another folder and on their way into a file.** The lines of a key are read between BEGIN and END, the rest of a file name by name. The private files of the whole repository are read, those of the project a worktree was made from, and those in a folder git ignores whole. A command that names a private file elsewhere teaches Usta its values; one Usta cannot read itself hides all that was printed. Not known: a file with secrets whose name does not say so.

**card-auto**

- The answer to the hook is `{"behavior":"allow","updatedPermissions":[{"type":"setMode","mode":"auto","destination":"session"}]}`, tried on Claude Code 2.1.358. It is `PermissionDecision::AllowInAuto`; the verdicts to Claude Code moved into `ade-bridge/src/engine/verdict.rs`.
- The word is there in the modes Default and Accept edits of Claude Code (`Cockpit::offers_auto`), on the card of a helper too. It is not on a plan, on what cannot be undone, on a card that moved into the terminal, on Home, or once Claude Code has shown that the account has no Auto. Whether it has is not known before the first try: if the mode stays, the chat says so and the word is not offered again.

### 0.6.3: the chat stays in place, 2026-12-25

**merge-steady**

- 2026-12-25. **A check that was stopped went on to its `git reset --hard`** (`ade-git/src/limit.rs`). Somebody put the files back and wrote their own while a check hid the merge; Usta saw it in time and sent the interrupt to everything the check had started. A shell that waits for a program does not end by that interrupt when the program ends in another way than by it: the program had just finished, or it hears the interrupt itself and leaves with a code, as `npm` and `node` do. Then the shell goes on with the next line, and Usta gave it five seconds. The next line of such a check is `git reset --hard`, and the work was gone. Now, when somebody else worked in the folder (`Ended::Disturbed`), nothing the check started runs one more step: everything in the group of git stands still at once (SIGSTOP, again until nobody new is there), then the gits of the check get SIGTERM, so they take their locks away, and all the rest gets SIGKILL. Only then git itself is told to end. Standing still comes first because of a try without it: programs killed one after the other let a shell see its child die and go on, 3 times in 63 under load.
  - What the check hid stays in `git stash list`, as before.
  - The limit of ten minutes and a stopped commit are as they were: first the interrupt, so a hook can put back what it moved away, five seconds later a kill. There nobody else has worked in the folder.
  - `checks_that_stash::a_check_that_is_stopped_does_not_go_on_to_its_reset` makes it certain: its tests hear the interrupt, wait until the work is written and leave with a code.
- **Two merges that began at once shared one draft of the gate** (`ade-git/src/join/gate.rs`). The script that stands before the hooks is written once for this Mac, beside its place, and then moved there. The draft was named after the process alone. Two merges in two projects, the first after an update of Usta or after macOS had cleared its temporary folder, wrote the same draft: one moved it away, the other ended with "No such file or directory". Worse, the second could empty the script the first already used, and an empty hook lets everything pass. Each draft has its own name now. `join::gate::tests::merges_that_begin_at_once_all_get_a_whole_gate` makes it certain.
- The tests of `checks_that_stash.rs` count the rounds of a check from the moment the work is written. Before, a slow Mac could write it 2 s late, right before the end of the check, where Usta has no time to look (the known issue of the `git reset --hard` that has begun). At a load of 50 on 3 cores a look took 0.45 to 1.15 s.
- Under load (`load.yml`, 30 copies beside six `yes` on 3 cores, 9 rounds): the short checks failed 12 of 72 runs before, 3 of 72 when only the tests were changed (twice the check that went on, once the shared draft) and 0 of 72 with the fix, `a_check_that_is_stopped…` 63 of 63 and 0 of 63, `merges_that_begin_at_once…` 63 of 63 and 0 of 63 (three times of these the script was there and empty).
- Known issue, wider than it was written: work written less than one look of Usta before the check begins its `git reset --hard` is lost, and the merge is made. On a Mac as busy as that a look is two runs of git and took up to 1.2 s.
- Known issue: when Usta ends in the few milliseconds in which everything a check started stands still, it stays so. `kill -CONT` wakes it. Before, this was so for git alone.
- `scripts/load.sh` gives every copy a temporary folder of its own, so each starts as on a Mac that has not run Usta yet.

**scroll-steady**

- **Why the chat jumped.** `TextViewState` parses a text over 4 KiB in the background, so its row was 45 pt high for a frame and 1,800 to 4,100 pt a moment later. GPUI's list remembers a row and an offset from its top, so whoever scrolled up into such an answer was thrown to its beginning. The state of a text was dropped as soon as its row was out of sight, so every return began anew. A second cause: the list computes a turn of the wheel from the row it painted last, and between two frames an earlier page or a trimmed row changes the numbers of the rows.
- **What holds now.** `crate::steady` wraps GPUI's list. It remembers which rows stood where in the last frame and how far the wheel turned since. After the layout it compares the first whole row with its due place, and lays the list out again (`Window::transact`) only when that differs by more than 0.5 pt. Whatever changes its height above is absorbed above; when rows come or go above, the row is held by its foot, since its own head may change. It holds nothing while the tail is followed, while a row folds, after a jump by code or a drag of the scroll bar, and when the width changes.
- A row whose text is still parsed or whose diagram is only guessed is not measured for good (`set_item_measurement_readiness`), so a short chat of unparsed rows is not taken for its end. The last 48 texts stay parsed. A diagram whose row went out of sight is laid out to its end and kept.
- Whoever changes the rows of the chat above the reader does it inside `Steady::shifts`; whoever leads the reader elsewhere calls `goes_elsewhere` or `goes_to_the_end`, which let go of the place.
- **Numbers**, `tests/all/steady.rs`, a chat of 28 turns with answers up to 9 KB (21 turns in the test that stays), wheel steps of 18 to 320 pt, a jump is more than 1 pt off:

| Run | Before | After |
| - | - | - |
| The whole chat up and down | 15 jumps, the worst 4,099 pt; 10,547 pt of wheel up, 32,672 pt down | 0 jumps in 770 steps, 52,989 pt both ways |
| An earlier page or the wheel between two frames | 8 jumps in 78 steps, the worst 4,054 pt, by the wheel alone 416 pt | 0 in 170 |
| Large diagrams in answers | 12 jumps, the worst 395 pt | 0 in 231 |
| An answer that is being written | 1 jump of 4,099 pt | 0 in 51 |

- Not touched: a long paste (`prompt.rs`) has plain lines whose height is known at once, the conversation in Team is not virtual and only grows at its end. Both were read, neither moves by itself.
- Known: within 1 pt of the end GPUI follows the end again, so a turn of the wheel shorter than that does not leave it.
