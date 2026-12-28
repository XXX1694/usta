## Changelog

### Fixed

- Taking Usta out of a project gives the project back as it was, for a project this version was added to. A `.claude/settings.local.json` that stood there before Usta comes back byte for byte, with its own spacing and order; a file and a folder Usta made go; the line Usta added to `.git/info/exclude` goes too. Before, the file was written anew in Usta's own layout, an empty `.claude` folder and the line in git stayed, and a file that held only `{}` was deleted. In a project an earlier version was added to, the file is still written anew and the line in git stays, because nobody can tell whose it is; the window now says both before it asks.
- `Remove…` in Settings and `Remove from Usta…` say before the answer what is not given back whole: how many files are written anew, how many cannot be changed, in how many projects the line in git stays. Two sentences for the decision, then one line for each of these, counted from the same steps that are then done. When no project holds a line of Usta, `Remove…` says so instead of doing nothing in silence.
- Settings no longer say that a chat offers to put Usta's lines back and that chats stay empty without them. Usta writes them again when Claude Code is started in the project, and says so.
- A new version that started is no longer taken away at your next quit, with the words that it did not start, when the folder of the update was full and it could not write that it had arrived: the mark of the exchange becomes the mark of the arrival. A new version is not put in place at all when it cannot be marked as new.
- A `.claude/settings.local.json` or a `.git/info/exclude` that is a link is never written. Before, a link inside the project was replaced by a plain file. The page of such a project says so in plain words: the file is a link, Usta does not write through it, the agents Usta starts are heard and a `claude` typed in a terminal there is not. A session starts as usual, the queue begins its tasks in the main folder, and nothing offers an install that could not work.
- The README says that a new version is put in place at a quit, what adding a project writes, and what stays on disk after Usta is removed.

### New words, for a reader of Kazakh (Б-12)

`settings`: `written_again` (in place of `chats_need_them`), `leaves` (shortened), `go`, `written_anew`, `stay_as_they_are`, `line_stays`, `nothing_to_take_out`, `lines_come_again`. `projects`: `its_sessions_and_their` (shortened), `files_stay`, `settings_come_back`, `settings_go`, `settings_written_anew`, `settings_stay_as_they_are`, `line_stays`. `fault`: `claude_settings_are_a_link`, `usta_writes_through_no_link`. `sidebar`: `settings_are_a_link`.

## Progress

Б-38, the first night. The item was two lines, so the work began with a map of what install and update do against what a person is told. What is closed is closed with a test seen red; what is left stands in `docs/backlog/next.md`.

### How it is built

- **One plan tells and does** (`ade-bridge/src/install/plans.rs`, `steps.rs`). `Installer::would_install` and `would_remove` return `Steps`: every write with its bytes. `Steps::told` names the files and what happens to each (`Makes`, `Changes`, `GivesBack`, `Removes`), `Steps::are_done` writes exactly those bytes. `install` and `remove` are the two in a row, so there is no second way to change a project. A file that already is what it should be is not written again. The window never carries out steps it looked at earlier: it counts them for the words and plans anew when the answer comes.
- **What stood there before** is kept in Usta's own data folder, `bridge/before/<hash of the folder>.json`, folder `0700`, file `0600`: the text of the settings file (or that there was none, and whether `.claude` was made), and whether the line in `.git/info/exclude` is Usta's. It is the only copy of the person's file, so it leaves only after the file is back: a leave that fails keeps it whole, and only a leave whose every step went through forgets it or cuts it down to the line in git. An install writes it before its first step, because that step writes over the file; an install that fails before it wrote the settings puts the earlier record back and takes away a folder it made. `Debug` of the steps prints lengths, never the text.
- **Byte for byte or honestly not**. The old text is given back only when the file, without Usta's lines, still holds what it held (compared as values, order of keys aside). Otherwise the rest is written anew and the step is called `Changes`, never `GivesBack`. A file without a line of Usta is never touched by a removal.
- **The line in git** goes unless a linked worktree of the project still has a settings file, which would show up in `git status` there. A file that cannot be read now, or that is a link, keeps the line known as Usta's for a later leave; only a file that is gone or that no longer holds the line lets it be forgotten. Without a record the line is never taken: a person may have written the same line. `Steps::keeps_the_line_in_git` says before the leave that it stays.
- **The window** (`ade-ui/src/cockpit/farewell.rs`): `Farewell` counts the steps of `would_remove` on a background thread; `settings/projects.rs` and `projects::confirm_removal` build their question from it. The note of every question now has the id `question-note`, so a test reads what a person reads; a picture of an earlier question with and without that element is the same byte for byte.
- **The update** (`ade-release/src/finish.rs`, `arrival.rs`): the mark `replaced` is written before the exchange and the exchange is refused without it; the mark and the exchange are one step, `arrival::marked_as_new`, and an exchange or a mark that fails leaves no mark. An arrival is said only by the mark `arrived`, as before; a new version that cannot make that file renames `replaced` into it, which needs no room. A mark that somebody else takes away is no arrival. The finisher of 0.11.0, which runs the first exchange to this version, understands it without a change.

### The map: install and first start

| What Usta touches | Where | Told before | State | Closed by / left |
| - | - | - | - | - |
| `<project>/.claude/settings.local.json`, hooks | `ade-bridge/src/install.rs:80`, called from `ade-ui/src/cockpit/commands.rs:82` (add), `terminals/lent.rs:54` (every start of Claude Code), `cockpit/agent.rs:104` (outdated lines), `cockpit/wiped.rs:27` (a terminal), `ade-host/src/queue/begin.rs:114` (queue) | nothing in the window, one sentence in the README | not shown | left: no line before a project is added |
| the same file, taken back | `install.rs:84`, from `cockpit/commands.rs:92`, `cockpit/farewell.rs`, `rehouse.rs` | `settings::leaves`: "everything of yours stays" | shown but not true: written anew, `{}` deleted, `.claude` left | closed, `fix(bridge)` |
| line in `.git/info/exclude` | `install/out_of_git.rs`; two more writers past the steps: a worktree slot (`ade-host/src/copies.rs:146` through `ade-git/src/actions.rs:77`) and `git init` (`ade-git/src/begin.rs:34`) | nothing | not shown, never taken back | Usta's own line with a record: closed, `fix(bridge)`; a line of an earlier version stays and the question says so; the two other writers left |
| what the removal will do | `settings/projects.rs`, `projects.rs:346` | static sentence; "The files on disk stay" | shown but not true | closed, `fix(projects)` |
| "A chat offers to put them back", "Without them the chats stay empty" | `words/settings.toml` | said | shown but not true: `Installer::mends` writes them at the next start, chats work without the file | closed, `fix(projects)` (words) |
| hooks in worktree slots | `ade-host/src/copies.rs:140`, taken out only when a free slot is collected (`copies.rs:94`) | nothing | not shown | left |
| `<project>/.git/usta/` checkpoints | `ade-git/src/checkpoint/shadow.rs:14` | nothing | not shown, never removed | named in the README; left |
| `~/.ade/worktrees`, `~/Library/Logs/Usta` | `ade-ui/src/launch.rs:145`, `storage.rs:37` | README | shown as it is | |
| the host `usta-host`, sockets in the data folder, no port | `ade-ui/src/terminals/host.rs:78`, `ade-host/src/place.rs:6` | README; the question at a quit | shown as it is | |
| installer, update and sign-in of Claude Code | `ade-bridge/src/readiness/step.rs:21` | the exact command under the button | shown as it is | |
| `claude mcp add`, `git config --global`, `.ade/config.toml`, agents and skills | by a press of the person | the command or the form | shown as it is | |
| login items, launch agents, shell profile, keychain, links in `/usr/local` | none in the code | | nothing is done | |

### The map: update

| Step | Where | What a person sees | State | Closed by / left |
| - | - | - | - | - |
| offer: wakes hourly, asks when the last answer is four hours old, on by default | `ade-ui/src/release/known.rs`, `ade-core/src/prefs.rs:142` | the feather; README | shown as it is | |
| quiet download and install at a quit | `release/ahead.rs:119`, `:216` | the switch in Settings | README said "loads", not "puts in place": not true | closed, docs |
| download, hash, signature, notarization, copy beside, trial start | `ade-release/src/fetch.rs`, `image.rs`, `stage.rs`, `begins.rs` | "Downloading n%", then "Checking the file" for all the rest | merely unsaid | left |
| restart: host, agents and terminals stop | `release/asks.rs:26`, `quit/apart.rs:43` | a question when somebody works; an agent that rests is stopped unasked | the feature map said "never without a question": not true | closed, docs |
| exchange, mark, open | `ade-release/src/finish.rs:215` | nothing | the mark was written after the exchange and unchecked | closed, `fix(release)` |
| the new one stays | `arrival.rs:45`, `finish.rs:275` | nothing | a mark that could not be written took a good version away, with "did not start" | closed, `fix(release)` |
| the new one does not start | `finish.rs:196` | "Did not start", the old one is back | shown as it is in the main case | left: after an install at a quit a version that dies before its own guard; a version that hangs; an old copy that cannot be proven |
| failures with their own words | `release/told.rs:67` | ten kinds have words and a button, the rest is "Did not work, macOS did not do…" | the feature map said "every failure": not true | closed, docs; the words left |
| failures of the quiet way and of the finisher (`quit`, `Taken`) | `release/ahead.rs:149`, `finish.rs:150` | log only | not shown | left |
| what stays on disk | `.Usta.app.update` beside the app until the next start, the image until arrival | nothing | merely unsaid | left |

The old version after a failure: seven tests of staging in `ade-release` hold it in place, whole and with nothing beside, and four tests of the exchange start it for real. No test starts it after a failure of staging, where the app itself is never touched. The line numbers of the update side were read by a helper and checked by hand only in `finish.rs` and `arrival.rs`.

### A debt this night showed

The tests of the exchange in `ade-release` (`finish::an_old_copy_that_was_changed_meanwhile_does_not_come_back`, `a_new_usta_that_does_not_start_gives_the_place_back`, `a_copy_that_somebody_holds_is_not_cleaned`) fail in a whole run on a Mac under load and pass alone and with `--test-threads=4`. Measured at a load of about 22: the sources of `beta` failed two whole runs of three, this branch passed three of three in four threads. They give the new program one second to be seen (`AT_ONCE`), and a loaded Mac starts a shell script later than that. The tests were left as they are.

### Decisions taken alone

- The record of what stood there before lies in the data folder, not in the project: nothing new appears in a repository.
- A link in the place of the settings file or of the exclude file is refused, also when it leads to a file inside the project. Writing through it would put lines with a path of this Mac into a file that may be committed, and the line in git would not cover it. The state has a ground of its own, `Ground::LinkedSettings`, which is quiet and does not keep Usta deaf: the agents Usta starts bring their hooks along, so a session and a task of the queue in the main folder go on. Only a `claude` typed in a terminal of such a project is not heard. When the file behind the link holds lines of an older Usta, the queue still does not begin there: those lines would speak a second time and Usta cannot take them out.
- The line in `.git/info/exclude` of a project an earlier version was added to is left: it reads the same as a line a person would write, and taking a person's line away shows a file with keys to git.
- A read-only settings file is still written through, as before; its rights and, on removal, its bytes come back. Refusing it would silence a typed `claude` in that project.
- Writing the record is tried, not required: without it the removal does what it did before and says `Changes`. Known: this is the one state from which a leave removes a file of the person, the one that held only `{}`; a file with more in it is written anew. No value is lost. It stands in the backlog.
- That Usta writes its lines again at every start of Claude Code is two days old and deliberate (`super-final-hooks`). The words were made true, the behaviour was left.
- A mark that cannot be written is told as `NoRights` with the folder of the update. On a full disk the advice in `why_no_rights` does not fit.
- Nothing was added to the first screen: its heights are fixed and another branch works on its motion.

## Design

- `ids::QUESTION_NOTE` (`question-note`): the note of a question of `dialogs::ask` and its kin is one element with a label. Nothing looks different: the quit question drawn with and without it gives the same picture byte for byte.
- A question that has more to say than the decision needs says the decision in two sentences and puts the rest below an empty line, one line for each kind of thing, only the kinds that occur (`Farewell::told`).
