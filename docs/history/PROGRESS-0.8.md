# Usta, history: 0.8.0, the code inside

Moved out of `docs/PROGRESS.md` on 2027-01-01 as it stood. History: nobody reads this file whole, grep it. Where it says above or below, it speaks of the one file it came from; `docs/PROGRESS.md` → Where the history is names the file of each part. What is open today stands in `docs/PROGRESS.md`.

### 0.8.0: the code inside, a line that knows its reason, sessions that will collide (2026-12-26)

- `Around::holds_its_work`: the copy has uncommitted files and they are of this session, by its own worktree or by its own edits. A folder shared with others is not guessed.
- `Pr::tells_checks` decides who speaks in the bar. A local failure stays when the PR has not failed: a fall is never hidden.
- `Rung::can_be_folded`, `Columns::is_low`: below 720 pt of height.
- 2026-12-26. `Cockpit::has_an_empty_panel` (`cockpit/frame.rs`) folds the panel up to 1000 points while git is read or is clean. A pull request, commits that wait, a rebase under way or a conflict keep it open. What the program itself opens (a terminal lent to a question, the first work of a fresh install) does not count as the person's choice; the choice lives until Usta is closed.
- When Usta does not know which files the person changed, the window of a return says so in sight; the other remarks are a hint of its first line.
- After a return the word that undoes it stands once, above the field; the row in the feed has it when that line is gone. The word above undoes at once, the row asks first.
- The words of a message are not searched among the commands of the palette, only `Go back to 09:45` and its synonyms.
- The button that keeps a decision was built for every answer of the chat and seen only under the pointer. It is built for the answer the pointer is on, for an answer already kept and for a screen reader (`session/items.rs`), held by `decided::the_mark_of_a_decision_takes_no_room_in_the_chat`.
- The words under the heading of the sheet of a PR dropped by 6 pt when it became Merged, because that heading is larger. It has one height now (`road::HEADING_OF_A_PR`).
- The scene `road` (`--demo road`, for the camera only) told of a lost project folder where the tree of commits stands. It tells the made-up tree now, and the merge lands in it.
- "0 commits made" came from the base branch without a pair on the server: nobody knows how much of it is new. Unless the session committed something, there is no road and Push is quiet (`Foot::when_nothing_was_done`).
- The digits of a figure that stand moved by a part of a point when the others began and ended their turn: the turn was drawn from the rounded right edge. It is drawn from the left one now.
- The verdict of a goal is a line of the transcript: `type: attachment`, `attachment.type: goal_status`, `met: true`. The evaluator is a Stop hook itself (code.claude.com/docs/en/goal), so its line may come after Usta heard the Stop: the engine reads on for a minute (`engine/goal.rs`, 0.7 s, then ever later), only while a goal is set or when it is not known whether one is.
- How a goal that ended at its own limit is marked was not seen in a live transcript. Claude Code 2.1.358 knows the difference ("Goal ended by its own stop rule"), so any field Usta does not know, other than null or false, and any older version keep it silent.
- What an earlier talk brought along is older than the session and is not told again.
- The card of an active goal goes with its verdict, whatever the verdict was. An impossible goal still leaves its card until the next `/goal clear`, `/clear` or the end of the agent: its line was not seen either.
**editor-again**

- 2026-12-25. The editor remembers. `desk.json` beside the drafts holds the open tabs and which one is in front; after a restart they stand there, and no file is read before its tab is looked at. It also says whether Usta ended well: after a fall an unsaved text says «Restored after a crash», otherwise «Not saved yet».
- A file that Usta was writing in place when it fell is offered whole again: a message on the screen, its tab in front, «Put the earlier text back · Leave it» (`AtStart::torn` was only counted before).

**editor-care**

- 2026-12-25. Nobody's work is lost by the tree or by a save (review of the tree, C-04, C-05). Taking back a new file asks when something is written in it, and the Trash is always told. A draft goes with its file and its folder (`Drafts::go_along`), and no file may take the name of an unsaved text. A save writes or refuses, it never joins by itself: what changed on the disk is met on the screen, told, and only then written (`Disk::write`, `Document::tells_whether_it_was_saved`).
- In a file above 256 KB what came is met again once the hand rests, instead of being joined in the main thread; a file above 2 MB can no longer be written into itself.
- Unsaved texts of closed tabs come back as tabs after a restart; closing such a tab says that its text is kept.
- 2026-12-26. The tree used to stand one file behind: the page told what is in front while it was being drawn, and GPUI calls nobody then. It is told after the drawing now.

**editor-chat**

- 2026-12-26. There are two views of the chat, the second one waits behind. It answered ⌘L as well and took the keyboard into a field nobody sees. Only the one in front answers now.
- 2026-12-25. ⌘L in the code gives the chosen lines to the message as a file with its lines, `@"lib/total.dart#L28-30"` (`ade_core::enclosed::with_lines`, `parted`). Nothing chosen: it only leads to the field, as before. Of a private file only the path is given. The tile leads back to the lines.
- The tree gives a file or a folder by its menu.

**editor-clash**

- 2026-12-25. The dispute with an agent about the same lines is settled in the text itself (C-05). `editor::settle` is the pure part: the places, a choice, what stays open. `document::contest` keeps the dispute: places go with every letter, 120 ms after the last one the three versions are met again, a choice that changed the text can be taken back with ⌘Z and the dispute stands as it was. ⌘S does not write while a place is open.
- The version of the other side stands on blank rows of the kit (`Spacer`) under the lines of the person: `editor::beside` lays the block over them in the same frame, from the fresh bounds of the row, so it neither lags behind a scroll nor covers a letter. The rows do not move the line of the cursor (`document::rooms`). Someone who types gets the block after 400 ms of quiet.
- `Basis::meets` says what the agent wrote over: when a line is as it was before the save, the page shows the lost lines at once and offers them back; when he wrote it anew, one quiet line with «Show» says so.
- What was not taken is put aside for 7 days (`Basis::puts_aside`).

**editor-desk**

- 2026-12-25. The third piece of the editor, still without a window: the tabs (`editor::desk`) and the one line above the text that says why something is not as usual (`editor::reasons`), with its words in `words/code.toml`. The order of the reasons and the words are those of the design.
- `ade-ui` depends on `ade-files` from here on.

**editor-diff**

- 2026-12-25. A line of the diff is changed where it is read (`panel/changes/one_line`): «Change the line» beside the note, or E on a line. It is written only if the line is still the one that was seen; an open file is changed in its tab. A toast undoes it.

**editor-doors**

- 2026-12-25. Two ways into the editor, while its door is open: «Edit here» comes first in the menu of a changed file, and a file in a drawing that is not among the changes opens in Usta instead of another program. With the door open the menu of a changed file is called «More», for it holds more than staging then; in a release it keeps its name.

**editor-file**

- 2026-12-25. The fourth piece of the editor, still without a page: an open file. `editor::disk` reads and writes in the background, `editor::document` holds the field, what the file was when it was read, and why it is not as usual.
- Saving joins what the agent changed elsewhere in the file and writes both; where the same lines changed, nothing is written and the text of the person stays as it is. Letters typed while a save is under way stay unsaved. What the save brought comes into the field as one step of undo, and the cursor stays at its word.
- An unsaved text is kept half a second after the last letter and comes back at the next opening. A private file is never kept.
- Not here yet: the choice between two versions of the same lines, the watch over a file that is open, what is left after a crash. `Basis::meets` already says what the agent wrote over; nothing shows it yet.

**editor-finder**

- 2026-12-25. ⌘K and ⌘P find files, lines and words of the project (C-02), behind the door of the code. `ade_files::search` looks for words in the text with the engine of ripgrep, over what is open and not saved; private files are never read. `command_palette::arranged` is pure: one best row, then the groups in an order that never changes. `finder` ranks the files in the background, `in_text` brings the lines as they come, at most 200.
- Enter pressed before the answer waits for it and goes to the first row.
- `Document::goes_to_a_spot` opens a file at a line, a column or a word. The tabs remember the last 50 files.
- Without a project at hand, and in a release, the palette stands as before.
- To measure: `cargo test -p ade-ui --release --test perf -- --ignored --nocapture fifty_thousand_files`, the line `palette_letters`.

**editor-firm**

- 2026-12-26. Both reviews of the editor are answered in one branch. Notes of what a person saved stand beside the points in the git folder as `by-hand`, one line a file, and are thrown away with the points.
- `RootWatch` of `ade-files` is the only watch over a whole folder; everything else follows single files.
- A release is built with the feature `code`; `image.sh` refuses an image without the grammars.
- `licences.rs` in `ade-files` names the terms a crate may have. A new one is added there by hand, with a reason.
- A language server hears whether its edits landed only after the window decided. `checkOnSave` of rust-analyzer is off, Usta asks for `runFlycheck` itself.
- `rest <ms>` in a driven script waits by the real clock, for servers and agents that are real.

**editor-folds**

- ⌘W closes the file when the keyboard stands on its tab. It used to close the window.
- 2026-12-25. A line inside a fold is opened when anything goes to it: a mistake, a found place, a link, a line of the palette (`document/folds`). Before that the cursor stood where nobody saw it.
- The pair of brackets (`document/pair`) skips words and remarks line by line, looks no further than 1 000 rows. A bracket inside a remark or words of many lines may be paired.
- C, Java, Ruby, shell and SQL have no grammar here; they fold by their indents (`editor/indents`), up to 20 000 lines.

**editor-follow**

- 2026-12-25. ⌥⌘F goes after the agent of the chosen session (`editor::follow`): its files open in one tab for a look, the place of the edit is in the middle and glows. Not more than one jump in 1.5 s; two helpers at once, it stays with the first until the file is done. A key, a click or the wheel over the code lets go, ⌘ does not. The end of the turn is told for 10 s and leads to Changes.
- ⌃- and ⌃⇧- walk back and ahead (`editor::trail`); following leaves no trail.
- ⌥⌘F used to open the replacement of ⌘F, behind the same closed door; that one is now the arrow of the bar and a command.

**editor-forms**

- 2026-12-25. «Format this language on save» is a command of the palette and off until it is chosen; the choice is kept by language in `desk.json`. ⌘S waits for the server one second at most, then saves the text as it is and says so. Closing and quitting never wait for it.

**editor-hunt**

- 2026-12-25. The project is searched and replaced in a tab of the code (`editor::hunt`): `model` holds the rows and is pure, `stream` is shared with `%` of the palette, `swap` makes the edits. A line is replaced only if it is still what was shown.

**editor-leave**

- 2026-12-25. The editor loses no letter when Usta goes. Quitting waits (3 s at most) until every open text is in its draft or saved. A text that nothing keeps, that of a private file or one the disk would not take, is asked about: «Save · Don't save · Cancel» when nothing else is at stake, one sentence more in the usual question otherwise. The Mac hears of it before it logs out, an update waits for it («After you save»).
- A tab lets its document go only when the draft is on the disk. A draft that could not be written brings the tab back with the question. The same tab opened again meanwhile has its document with it, undo included.
- «Save» in the question of a closing tab waits for this very save (`Document::saves`). When it is refused the tab stays, says why and hears again; before, a later ⌘S closed it.
- A link that leads to a private file is private too.

**editor-lines**

- 2026-12-25. Without a server the editor moves, doubles, removes and comments lines, chooses the next or every same word (`editor::{lines,remark,same}`, pure), finds and replaces in the open file (`editor::find`, the same engine as the project search, so letters of any alphabet are met in any case), and marks what changed since the last commit (`ade_git::{committed_text,line_changes}`, `editor::gutter`). A click on a mark shows what was there and puts it back.
- Commands that need an open file are in the palette only while there is one.

**editor-links**

- 2026-12-25. A path in an answer (`` `lib/total.dart:12` `` or a link to a file) is a link when the file is there (`session/paths`), and opens in the code at its line. The files are looked for in the background and in one place for the whole feed; a message is turned into links only after it was poured out, and one with a drawing is left as it is.
- Not done: the terminal and the output of commands.

**editor-live**

- 2026-12-25. An open file follows what happens to it on the disk (C-05, the first half on the screen). `Disk` watches every open file (`ade_files::Watch`), a return to the window looks once more, and `Document::looks` meets what it finds: an edit elsewhere is joined at once, one step of undo; the same lines are left as the person has them (the choice comes next); a file that is gone says so and forgets it when it is back. A look that was overtaken by a save or by another basis is thrown away and taken again.
- Who wrote is known from the edits the agent reports (`Cockpit::hand_in`): the name stands in the line when the report is at most 5 s from the change. Another program has no name there.
- An edit of the disk moves neither the line of the cursor nor, when the cursor is out of view, the first line in view (`document::bringing`).

**editor-merge**

- 2026-12-26. `ade_git::merge_here` leaves a merge open in the folder of the session, with the base in the marks (`diff3`). The editor reads mine, theirs and the base out of the marks and shows them as a dispute; the marks stay in the file until the last place is settled, so nobody commits a half by accident.
- An open tab comes to a conflict in two steps (`Parting::road`). First it takes in what git joined by itself, with my side as the text it meets; a line typed at such a place is asked about. Then it stands on the common ancestor, and the places of the conflict are asked about. Only a choice of the person writes the file.
- A conflict without the base in its marks (plain `git merge`), or with the base equal to one side, has a base that nobody wrote, so the place is always asked about, also when one side deleted the lines.
- `ade_git::is_parted` waits up to two seconds while `index.lock` stands: git writes the files first and its list after them.
- The merge a file belongs to is found by the file, not by the session in front.
- What is settled is told to git with `git add` as the file is saved. How many files are settled is read from git (`--resolve-undo`), so it survives a restart.
- `editor::facts::facts` tells the bar below where the cursor stands and how the language server does. The bar listens to the page of code and to the field in front (`bar/reading.rs`); a press on a cell is F8 or ⌃G.

**editor-offers**

- 2026-12-25. Words are offered while one types (`editor::tongue::offering`): asked for 100 ms after a letter, `.` or `::`, narrowed down by Usta until the server says its list was cut. Enter and Tab take one, ⌃Space asks, Escape shuts. Nothing is offered in a comment or in a string.
- A snippet is read by `tongue::snippet`; Tab and ⇧Tab walk its places. What an offer brings along (an import) comes after the word, so a slow server does not hold the hand.

**editor-output**

- 2026-12-26. `code::output_block` underlines the place in a line of a command or of a check, `session/paths::lead` asks the same memory as the links of an answer whether the file is there. The first file of a line leads. A diff and the output of other tools stay as they were.

**editor-outside**

- 2026-12-25. «Open in…» in the tree lists the programs found on this Mac (`outside`, by bundle id through `NSWorkspace`), the last chosen first, and «Default app» below. A file that stands open goes with its line and column. JetBrains programs are asked through `open -na … --args`, so Usta never holds or ends them. Nothing goes through a shell.
- Not tried with real programs. The tool of Xcode was seen in its place on a Mac; the places of the others are from memory, and a program without its tool in place is not offered.

**editor-page**

- 2026-12-25. The fifth piece of the editor: the page «Code», behind the door `closed::Part::Code`, so nobody with a release sees it. ⌘E goes to the code and back to where the person was; ⌘S saves, ⌘W closes the tab and only without one the page, ⌘⇧] and ⌘⇧[ walk the tabs. Outside the code these keys mean what they meant.
- A key without a context counts as if it were bound at the deepest place, so a key of the window wins over one of a page around it. A page that wants ⌘W for itself has to name the place where the keyboard is (`CodePage || (CodePage > Input)`) and to be bound after the window; `>` is weaker than `||`, hence the brackets.
- In this step the code stands in the place of the chat (variant «В» of the paper). The chat beside it comes with its own piece.
- What a fallen Usta left in the files is looked after once at the start, in the background; no file is read before that is done (`Disk::begin`).
- Not here yet: a picture is told as «not text», «Open in…» opens the usual program at once instead of a menu, the way from Changes and from a drawing.

**editor-pictures**

- 2026-12-25. A changed picture is shown before and after in the changes (`panel/changes/pictures`), with its size in points and in bytes; up to 20 MB, up to 24 pictures at once, read in the background. A picture that cannot be read is told as a binary file, as before.
- Not done: one above the other and a slider, the checks behind a clear picture.

**editor-place**

- 2026-12-25. The chat stands beside the code: opened from a chat, the code takes the middle and the chat becomes the first tab of the panel (`PanelTab::Chat`, only in `CenterView::Code`). The panel opens for it when there is room and is as it was after the code is left. Without room the code has the middle alone and ⌘L leads to the chat.
- `Cockpit::shown_session` names the chat beside the code too, so what is read there counts as read.
- The move itself has no motion yet.

**editor-remedies**

- 2026-12-25. ⌘. in the code opens what the server can do here, fixes first; without anything it says «Nothing to fix here». What is chosen is one change over all its files with one undo (`CodePage::sweeps`). A server may ask to change files only for a few seconds after a command of its own was chosen; at any other time it is refused.
- Outside of the code ⌘. still stops the project.

**editor-renames**

- 2026-12-25. `ade_files::write_all` changes many files as one: every stamp is looked at first, a file that changed meanwhile is left and named, a full disk puts everything back, `put_back` undoes it without touching later work. `CodePage::sweeps` is the same for the open tabs: a tab with unsaved text is changed and not written.
- F2 renames a symbol where it stands; when it stands in more than one file, the files and their counts are shown first and nothing is written until the second Enter. The line above the text undoes all of it.
- «Format the file» is a command of the palette without a key.

**editor-rest**

- 2026-12-26. A file of the changes shows 500 lines, because the list knows files and not lines. The cut line leads into the code, where every line is there and the marks of git stand beside them.
- In the palette the symbols that have the typed words stand first; servers, pages and decisions of the project stand in the finder too.

**editor-symbols**

- 2026-12-25. `@` and `#` in the palette are the symbols of the open file and of the project (⌘⇧O, ⌘T), ⇧F12 lists where a word is used. When there is more than one place to go to, the palette opens with the lines themselves (`command_palette::open_places`), and typing narrows them down.
- Without a server the palette says why there are no symbols instead of «nothing found».

**editor-terminal**

- 2026-12-25. Paths in a terminal (`terminal/pointing`): `Snapshot::whole_line` joins the rows that the grid wrapped, `ade_files::link::places` reads the path, the disk is asked in the background, and only a file of the project is underlined. The press goes through `PlacePressed` to `Cockpit::open_told_place`, the same way as from the chat.
- Not done: a path that a program itself broke over two rows is not joined.

**editor-text**

- 2026-12-25. The first piece of the editor: the text knows its language and its colours. Fourteen grammars of the kit and one of Dart; the name of a file gives the language (`editor::langs`). Nothing of it is on the screen yet. The grammars are about 18 MB by the probe, so they stand behind the feature `code` of `ade-ui`. It is off in a release until the page of code opens for everybody in 0.8.0: then `bundle-macos.sh` has to ask for it. `driver` turns it on, so clippy sees the crate with and without it and the tests run with it. Without the grammars the lexer paints every language it knows. By hand: `cargo run -p ade-ui --features code`, and the measurement of typing needs `--features code` too.
- The chat and the diff keep the lexer of Usta: it needs no whole file and paints a line of a diff.

**editor-tongues**

- 2026-12-25. A new crate, `ade-lsp`: a client for language servers with no crate of the protocol behind it. `wire` reads messages and passes over what a shell prints before them, `client` numbers questions, takes back those nobody waits for and always answers the server, `life` is a pure automaton (three falls in five minutes and it lies, ten minutes without a question and it rests), `book` sends only what changed, `place` turns UTF-16 into bytes, `pool::Servers` is one thread that owns every server: one for a root and a language, at most six, three of them of Rust.
- `Servers` never blocks: every question is a future, and dropping it cancels the question on the server.
- A server runs through the login shell (`Program::as_in_the_terminal`), so it finds the same programs as a terminal. It leads a group of its own, and the whole group ends with it.
- Tests speak with a pretended server, `tests/all/pretend.rs`: the test binary runs itself. No live server was started.

**editor-tree**

- 2026-12-25. The files of a project stand at the bottom of the sidebar, beside the commits (C-01), behind the door of the code. `ade_files::tree` reads one folder at a time in the background, in the order of a person, knows what git ignores and joins folders that hold only one folder. `ade_files::index` lists the whole project for the filter, `ade_files::rank` finds a file by a few letters, also typed on the other layout.
- `files::model` is the pure tree: what is open, the rows, a name being typed. `files::Files` reads, watches the open folders and follows git, the agents (`Cockpit::hands_now`) and the file in front.
- New, renamed, moved and binned files: the last deed can be undone. A tab goes with its file (`FileMoved`). A file an agent is editing, one with unsaved text and a folder of more than 20 files are asked about before the Trash.
- `Watch` can follow a folder too: it tells when something in it came, went or changed its name.
- To measure: `cargo test -p ade-ui --release --test perf -- --ignored --nocapture fifty_thousand_files`.

**editor-two**

- 2026-12-25. The second area (`editor/page/areas`) is one more open file beside the one in front. A press inside it, or its tab, changes the two over, so every command keeps working on the file in front. It closes with its file. When the sidebar takes the room, it steps aside and comes back with the second area.
- The room for tabs now counts the panel on the right: beside the chat they ran under it.
- Not done: one file in both areas, the areas after a restart.

**editor-typing**

- 2026-12-25. The second piece of the editor: typing. A bracket, a quote and Enter ask whether they are typed in code, in a text or in a comment. The kit answers with a parse of the whole file on the main thread, up to 5 ms for a key; `editor::typing` answers from the line of the cursor and from what is left open above it (`editor::opens`), and reads again only from the line that changed. In the probe Enter went from 9 to 1.7 ms in a file of 10,000 lines; `tests/perf/editor.rs` measures it in the real field with a budget of 8 ms.
- A file keeps its own indent: tabs or the step its lines have. An empty one gets the usual one of its language.
- SQL, C, Ruby, Java, Less and a Dockerfile have no grammar in the program and are painted by the lexer of the chat (`editor::lexed`).
- In Rust an apostrophe is not doubled, it begins a lifetime. In Markdown and in plain text nothing is doubled.

**editor-vim**

- 2026-12-26. `ade-vim` has no window: a key, a text and a cursor go in, one edit, a cursor and wishes (save, close, undo) come out. 475 lines of `tests/all/as_vim_does.txt` are what the real Vim 9.1 did with the same text and keys; a new command is added there the same way.
- Not there: marks, macros, `it` and `at`, blocks of columns, `:g`, `:e`, windows of Vim. `u` takes back a command together with what was typed after it: the window remembers the text before each command and walks the undo of the field until it stands there (`editor/vim/steps.rs`).
- Undo of Vim is kept for every file apart. The start of an insert goes along with lines the agent brings above it, so `.` repeats only what was typed. The text is copied once after a change, not at every key.

**editor-voices**

- 2026-12-25. The editor speaks with language servers, behind the door of the code (`editor::tongue`). A server runs code of the project, so it starts by itself only where the checks were approved; elsewhere a line asks once, and the answer is kept in `desk.json`.
- Mistakes go with the text while the server thinks. F8 walks through them when there is nothing to settle, the words of the one at the cursor stand at the end of its line and move nothing.
- What agents change on the disk is told to the servers from the state of git.
- F12 and a click with ⌘ go to the definition, resting on a word shows what the server says of it.

**ideas-collide**

- What a copy holds is git's own: commits after it left the trunk and what `git status` lists, so edits by `sed` or a formatter count. The events of the tools are used only for two sessions in one folder, where git cannot tell them apart.
- Two copies are compared only when they share a file. Then `ade_git::Trial` merges them for real with `git merge-tree`, with an index and an object folder of its own in the temporary folder: nothing is written into the repository, no hook runs. The places are the conflict marks git writes.
- What the trunk brought is taken off: a conflict with a newer `main` is not blamed on the other session.
- What the trunk has already is taken off too: when the two copies left the trunk at different places, the older one is first merged with the newer place, so a branch that was squashed into `main` and still stands open meets nobody. For a session on the trunk itself the same is asked of its commits.
- The result is kept as long as the shared files stand as they were, so an agent that edits other files costs no merge.
- Locks and generated files (by name, or `linguist-generated`) are told only when they collide.
- Known: work on the trunk itself is counted from where Usta first saw the folder; two clones of one repository are not compared. A squashed branch and a copy that has not taken the new `main` yet are still told: that copy will collide, with `main`.

**ideas-fork**

- 2026-12-26. **A conversation goes on in a session of its own** (`cockpit/slots/forking.rs`, door `Part::Fork`). Claude Code makes the copy, Usta writes nothing into its files: `claude -p '/goal clear' --resume <id> --fork-session --session-id <new>`, with `--resume-session-at <answer>` for an earlier message. No model is called. Then the new session starts as every resumed one, with `--resume <new>`.
- **Why `/goal clear`:** a goal of a session that is closed comes along with `--fork-session` (seen on 2.1.358: the copy said "Goal cleared: …"). The file of the original did not change by one byte, so its goal stays.
- Seen live on 2.1.358 with Haiku in a scratch repository: a copy cut at the first message knows its word and not the second message; made from another worktree of the repository it runs there; the original has the same hash before and after.
- The place in the conversation is found in the transcript by the words and the time of the next message (`ade_bridge::answer_before`). When it is not there, for example after `/clear`, nothing starts and Usta says so. Nothing is guessed.
- `StoreAsk::Fork` copies the rows of the chat with ids of their own (`EventId::derived`), so nothing of the copy shows in the original. What the original had spent is not counted again. An older host does not know this ask: then the chat of the copy begins empty and says so.
- In a worktree of its own the copy begins at the commit of the original and takes its uncommitted files along (`ade_git::bring_edits`), but only when it goes on from the last message: the files of an earlier moment are not known. A file that cannot be put does not stop the others, is left as the commit has it, and is counted among those that stayed. What stayed is told in a line. A session that already has a worktree always gets a new one.
- Text from strangers in the conversation is remembered for the copy too, so the guard asks there as in the first one.
- The menu asks for the copy only after it has closed: with the keyboard still in the menu Usta would take the person for gone elsewhere and leave the new session in the background. A test of the menu found it.
- No checkpoint of its own for a goal: `/goal` fires `UserPromptSubmit`, so the point is taken already. The goal card got the sign that leads to it.

**folder-trust**

- **Trust in a folder** (`ade-git/src/trust.rs`). `git clone` brings no `.git/config`, an archive, a shared disk or a USB stick does.
  - What was proven before the change, by only looking at such a folder the way the window does (`strange_config.rs`, 22 kinds of settings, 22 readings, on Linux; the same calls by hand with git 2.52 on macOS): `filter.*.clean` and `filter.*.process` ran in `snapshot`, `changes`, `secrets_unkept` (gix) and `to_commit` (git); `core.fsmonitor` ran in eight readings, even in `ls-files` for the list of files, and in the watch itself. Both also from a submodule and from a linked worktree, the filter also from `config.worktree`, `include.path` and `includeIf "hasconfig:…"`. `core.sshCommand`, `credential.helper`, `core.askPass`, `remote.*.uploadpack`, an address `ext::` with `protocol.ext.allow`, `merge.*.driver`, `filter.*.smudge`, `gpg.program` and the hooks in `.git/hooks` did not run while the folder was looked at; by hand they ran at a fetch, a merge, a checkout or a commit. `diff.external`, `diff.*.command`, `diff.*.textconv`, `core.pager` and the editor never ran: every diff of Usta says `--no-ext-diff --no-textconv`.
  - One gate: `repo::open` and `run::Git::command` both ask `trust::allows` first, so no call of git and no reading by gix can pass by it. The config is read with the parser of gix, includes are followed whatever their condition says, submodules are found by the index. A config that cannot be read closes git as well; an index gix cannot read closes only the calls of git itself, because gix finds no submodule there either and the history stays readable. What was read is remembered by the stamps of the files, a second look costs a few `stat`.
  - **Never started instead of asked about**: `core.fsmonitor` is switched off by the environment (`ade_core::git_starts_nothing`) in every git Usta starts, also the two outside of `ade-git` (`brief.rs`, `gates/state.rs`). It reaches submodules too. The price: a big repository with the watcher of git is read without it.
  - **What counts as usual** (`trust/usual.rs`) and why: Git LFS and git-crypt, exact words and a program by its bare name or in a folder of installed programs, because the archive cannot put a program there; `core.hooksPath` inside the project (husky, lefthook, `.githooks`), because it can do no more than `.git/hooks`, which every program of git runs as well, and both run only when the person commits, pushes, merges or starts a session in a worktree; `ssh -i <key>` with harmless options; the usual keepers of passwords, `gh` and `glab`; `gpg` and 1Password; `merge.ours.driver = true`. Any sign of a shell (`;`, `$`, a new line) makes the line strange. `nbstripout` is asked about: `python -m` takes a module from the folder itself.
  - Also asked about, by the documentation of git and not tried: `core.gitProxy`, `core.alternateRefsCommand`, `gc.recentObjectsHook`, `hook.*.command` (git 2.52 does not know it yet), `gpg.*.defaultKeyCommand`, `remote.*.receivepack`, `remote.*.vcs`, `lfs.extension.*`, `lfs.customtransfer.*`.
  - **Settings that lead git to another server** are asked about too: `http.proxy`, `remote.*.proxy`, `http.curloptResolve` (tried by hand, git talked to the other server), and by the documentation `http.sslVerify = false`, `http.sslCAInfo`, `http.sslCAPath`, `http.proxySSLCAInfo` and `http.saveCookies`, each also for one address (`http.<url>.*`). Not asked about: `url.*.insteadOf` and the address of `origin`. They can name any server as well, but the keeper of passwords gives a key only to the server it belongs to.
  - The answer is kept in `trusted-folders.json` of the data folder: the folder of the repository and a SHA-256 of every line, never the line, which may hold a password. A new or changed line is asked about again, a line that went is not. One answer serves all worktrees.
  - While git is closed: `is_repository` and `has_commits` still answer, so nobody is offered to begin a new repository; secrets are looked for by walking through the folder; the night does not start an agent there.
- **Trusted folders in Settings** (`settings/trusted.rs`) stand under Projects, because Settings has no chapter about safety. Without a trusted folder there is no row. Forgetting needs no question: the next call of git asks again.
- **The card of a commit names the private file** (`Wish::private`). The name is looked for again when the card is made (`server/looks.rs`), only for a command with `git add` or `git commit`. Such a request cannot be allowed on Home, where the line would be missing.
- **Copies of the store** (`store/copies.rs`): older than 30 days go once a day (`Tidies`), all but the way back go together with a deleted session or project. The way back is the newest copy with an older schema.

- **`gh` and `glab` count as the net** (`guard/downloaded.rs`): `gh gist view … | sh`, `gh api … | bash`, `gh release download … && sh i.sh` ask like `curl … | sh`. What they say of this Mac (`completion`, `auth`, `config`, `alias`) stays quiet, so `eval "$(gh completion -s bash)"` does not ask.
- **A command ends in the chat also when its secrets are not found in time** (`engine/hushed.rs`). The search through a folder has five seconds. After that the end of the command is told with its output hidden, and the search goes on beside and still teaches the bus. Before, a search of ten to fifteen seconds (a huge repository, a disk on the net) made the supervisor raise the session again, and the end of the command was lost without a word. A search that falls hides the output too; before, it let it through.

**forge-mend**

- The host does it (`ade-host/src/queue/mends.rs`): it follows the PR with a keeper of its own, reads the logs of the failed checks, and types them through `Desk::delivers` with the key `repair:<PR>:<commit>`, so one commit is sent once, whatever happens in between. The rule is `ade_core::forge::Repair::next`, the memory `forge_watch` and `forge_repairs`.
- Only the names of the checks and their logs are sent. The title of the PR, comments, reviews and issues are neither read nor sent, a test holds both.
- `OwnWords::of_a_repair` is the fourth way Usta may begin a turn (`tests/all/ways.rs`).
- The window asks with `BusEvent::Mends` and hears `BusEvent::Mending`. Without a host the button is not there.
- Asked for again after it stopped by itself, it gets three new tries; a message that never arrived is looked for in the conversation before it is typed again. Once off, the host asks the server nothing more.
- A log the server does not give is asked for again after two minutes, or when its limit ends, and the line says that it is waited for.
- `AgentIs` names who holds the repair after the message: the agent left, reached its limit, waits in the chat. After a restart the host recalls from `queue_sends` when the last message was heard. Asked for again after "it committed nothing", the same commit gets one more message with a key of its own (`repair:<PR>:<commit>:2`).
- A PR a window follows (`BusEvent::Forge`) is let through by the host now: before it was refused and every news of it stood in the journal as an error.

- `guard/downloaded.rs` follows what came from the network through one command: a pipe, a substitution, a name, a file. `shell_steps::linked` tells what feeds a step and what stands inside it. The rows go both ways in `guarded/commands.tsv`.
- The log of a check goes without the mark of a stranger's text, so the night does not stop at every command (decision 28). The question says who else may write in a log.
- `gh run view --log`, `--log-failed`, `gh pr diff`, `gh release view` and the logs of jobs mark the session (`guard/foreign.rs`).

**ideas-blame**

- Where a line comes from is replayed, not guessed (`ade_git::why`): the text of the file at every point of the chat, and between two points the edits of the agent, laid in their order. What an edit does not explain is a command or a formatter ("not by an edit"), what changed between two turns is the person's, and where another session works in the same folder it is "not known".
- What changed in a turn and by no edit stands in a group of its own, never under the message as work of the agent. When the person saved the file in the editor meanwhile, that is said.
- A check is looked for past the next message too and is then called later. For a change at an unknown moment only the check at the end of the turn or a later one counts.
- A block that moved keeps its message: two lines and 24 letters are enough to know it again.
- The reading starts with the click, so opening a diff costs nothing more; the test has a file of 10 000 lines and twelve turns.

**editor-door**

- 2026-12-26. The door of the editor is open: `Part::Code` in `closed.rs`. To shut it again, give `is_open` back its look at the release for `Part::Code`.

**night-signs**

- 2026-12-26. `Mend::need` (`ade-host/src/queue/mends/one.rs`): checks that run and a push GitHub has not seen yet are work for the Mac. Checks are waited for 6 hours, a push 10 minutes; under 20 % of battery the Mac may sleep as before.
- The list of points is merged, not replaced (`Backs::learns`): what came while it was read stays, what was known before and is gone from the disk goes.

**home-still**

- Time on a Mac of GitHub, nine rounds, v0.5.1-beta.28 to 1aecc68b4 (0.7.0): the chat, Home at work, two chats and the start are within 10 %, Home at rest is 12 % slower with an agent and 13 % without. The two changes below came after it, their time is not measured.
- A third of a frame of a resting window went into the letters of code beside the page (`field/`). What is written there is kept until a width or a height changes, and the shaped lines too while no agent works and the pointer is away. `field::tests::what_is_kept_is_what_would_be_written_anew` changes every fact of the scene and compares with a field written anew; a new field of `Scene` does not compile until it is named there.
- `Cockpit::collisions()` is asked at every draw of Home. For every pair in one folder it gathered, sorted and copied the files both had changed: 739 million instructions a frame with 48 sessions of 1,500 files. The files of a pair are kept with what they were read from, the edits of each, the folder and the view of git (`cockpit/collisions/shared.rs`), and are compared again when one of these is another.
- `app_run::a_door_held_by_a_stranger_is_told_until_it_is_free` fell on Linux by chance: `alacritty_terminal` 0.26.0 drops the last words of a program that ends while the window holds the terminal, for the read ends there with an error (`event_loop.rs`, `pty_read`). By its source a Mac keeps them. The command of the test waits a second before it ends: 144 of 144 passed, twelve at once.

**final-hooks**

- **The hooks travel with the agent** (`Installer::guards`, `for_one_session`, `Kit::for_the_queue`). The groups of `.claude/settings.local.json` go word for word into `--settings` as well, for the window and for the night. Seen live on Claude Code 2.1.358: the same command text in both places runs once, even when the timeout, the caption or `async` differ; another text runs twice. So the text of a command must stay the same in both places, `a_session_is_given_the_hooks_of_the_file_word_for_word` holds it. The lines of 0.7.0 are the same as today's, nothing speaks twice after the update.
- **The file stays**, for a `claude` somebody types in a terminal session. It is put right (`Installer::mends`) before every start of Claude Code, on the thread that opens the terminal, so the agent never reads older lines. A terminal session puts it right when it opens. When Usta looks at the folders (a page is opened, the window comes to the front), a wiped file comes back (`cockpit/wiped.rs`). A folder that is gone is not made again, a file with a mistake is left as it is, what the person took out in Settings stays out until Claude Code is started there.
- **The night takes the hooks from the host itself**, not from the kit a window left, so a kit written by an older window cannot start an agent without them.
- **The line is 8 to 9 KB.** zsh and bash do not print it (tried in a terminal, also when the program is not found). `ps` shows it; it holds paths and no secret. fish reads two backslashes in single quotes as one, so a backslash goes as `\u005c`.
- **A status line of the person or the team** keeps its place: such a session is given the hooks without our line.
- **The status line is no sign that the hooks live** (`engine/post.rs`). Alone it does not open the composer: the start says that Claude Code has not answered, with "Start again". After a hook spoke it carries a long thought for ten minutes, then "No news from Claude Code" comes three minutes later.

**final-quit**

- 2026-12-26. **What a leaving window counts** moved to `quit/holding.rs`. A session counts when a terminal runs in it or when a guest is active in it (`Cockpit::has_a_guest`, not `has_agent`: the stand-ins of a demo must not hold the Mac up). A guest at rest is stopped without a question, as Claude is.
- While the history is shut the window has found no terminal of the host, so `apart::living_unseen` asks the link. `Some(n)` counts as terminals, as at ⌘Q, for the update and for the end of the Mac's day. `None` (another protocol, a silent host) is `Holding::is_unknown`: only the update asks then, because it ends the host with everybody in it; ⌘Q leaves the host alone.
- With a host the question about files comes first and goes on to the question about agents. The second one is opened by `window.defer`: Enter answers a dialog before it closes, and one opened at once would be closed in its place.
- `Link::living()` counts guests too: `Welcome::guests` says how many sit at the host, a frame `Guests` tells every change. An older window skips the frame, an older host sends no number and has no guests.

**final-stop**

- **A turn the person stopped is not its end.** Stop in the chat, Escape and a question closed in the terminal all come as the hook `Interrupt`. The bridge writes `TaskSession::stopped_at` and keeps it until the person writes: with a helper in the background the session goes on as `Working`, and the turn Claude Code begins when the helper reports is nobody's word. `Sight::news` turns the mark into `QueueNews::Interrupted`, and the task is `Asked` for the reason `Person`: no new step and no new words, "You stopped it." was there. A stop during the checks is the same, not a failed check.
- `QueuedTask::was_interrupted` is what nobody may go on from by themselves (N-13): it is not put aside with the others when the host rests, an agent that ends then ends the task as stopped by the person, and after a restart of the host the agent comes back to its conversation and is told nothing (`Rise::StandsBy`). If the window has already brought it back, the queue goes along with that one instead of starting a second.
- **One copy for several tasks never worked.** The copy was leased to the session of the task that began it, and the next session was refused with `SlotTaken`, so a task "in the worktree of the task above" was told as "The worktree was not made" the moment its turn came. `Pool::hands_over` gives the lease from a finished session of the same copy to the next one and touches no file; without it a copy with uncommitted work could not be given at all.
- Who shares a copy is told by `began_its_copy`, up the chain of `SameCopy`. One works there at a time: the next waits (`AfterTask`) while another of them is at it or while the person goes on in the chat of a finished one, and the agent of the finished one ends when the next begins. The copy is kept while somebody still comes to it, also after its first task was seen.
- Only a turn that began after the stop can end such a task, so late words of the stopped turn do not. The mark is not kept in the store: after a restart of the host the helper is gone with its agent, and the reason of the task says enough.
- **A SQLite file in a worktree is written over only if Usta made it, or if it lies there as Usta brought it** (`base/brought.rs` reads `slot-N.brought.json`, the files of `.worktreeinclude` and the cloned folders; the format is held by a test of the host that goes the whole way). Rows that are still in `-wal` or `-journal` count as data. An empty file does not. Everything else is `Trouble::WasThere`.
- Turning the databases off keeps the record of a file for the same work. For other work in the same worktree the claim is dropped: whose file it is then, nobody knows.
- `Bases::known_to` tells an unreadable record from none: it closes the common base as an unreadable list does. The host asks it after a restart and has the morning say that the worktree had no database of its own.
- A record that could not be written is `Trouble::NotWritten`. `Yard::equips` refuses such a worktree for everybody, the queue and the window alike: after a restart nobody would know its database, and its checks would go to the common one.
- A link in the place of the file holds no data: the worktree gets a file of its own instead, also when the link came after Usta had given one.
- **A variant is the exception to waiting:** its group is compared only when every variant is over, so a stop in its chat is `Stopped`. Its agent stays for the same minute as after an ordinary end.

**board-beats**

- 2026-12-26. **A pass is told only while the checks hold** (`Proof::checks_of_the_project_hold`). The bar took a bare `GateStatus::Passed` over an open proof, so a turn that was stopped, or an edit of the person, stood beside "Checks passed". The bridge now forgets the pass of an earlier turn when a turn is interrupted, fails or goes back to a point (`forgets_the_pass`, `files_went_back`).
- `cockpit/collisions/book.rs`: a copy that could not be read keeps what was known of it; before, one failed read took the row off Home and folded it.
- The demo of three devices in the tests runs by the frames of the window (`Beats::by_hand`), not by the wall clock: on a slow machine the run ended before its pictures were drawn.

**first-state-1**

- 2026-12-26. **Who says whether work is checked**: `evidence.rs` of the window, `Checked::of(session, judged, pass_is_over)`. `Judged` is what a `Proof` says, kept beside the proof until the proof or the tongue changes (`cockpit/proofs.rs`), so a draw of Home reads it and does not count it. The bar, a row and Home ask this one function; Changes shows `Judged::evidence` whole.
- `Passed` of a session is believed while the last known proof, even one of an earlier turn, still holds (`Cockpit::pass_holds`), or while checks of this turn are newer than that proof: the proof comes half a second after the turn.
- A proof counts for the last turn that did something: turns that only read, by tools or by commands, keep it (`Turns::last_worked`).
- A save in Code ages the proofs of the sessions of that folder at once (`Cockpit::a_person_saved`), also in a folder without git. An edit from another program is seen when git of the folder is read again; then the proofs of all sessions at rest there are read, not of the open chat alone.
- What fell is known to `CockpitState::fell` beside the moods of the PRs, so that the sidebar, Home and the count in the bar put the session in one place.

**papers**

- One train carries the code of 0.8.0 to 0.11.0, a release differs by the doors that are open. A note of a branch is folded into the journal with the release that opens its door, the rest waits in `docs/notes/`.
- The three films are the code with an edit of the agent, a conflict and the reason of a line (`news/clips/{code,conflict,why}.json`).
- The test of the wing in About reads the newest line of `about/versions.rs` by itself, so a new version needs no new numbers in the test.
