<p align="center">English · <a href="README.ru.md">Русский</a> · <a href="README.kk.md">Қазақша</a></p>

<p align="center">
  <img src="assets/icon/usta-alive.svg" width="160" alt="The mark of Usta: an eagle's head that is typed line by line, then its eye lights up">
</p>

<h1 align="center">Usta</h1>

<p align="center"><b>Give the tasks in the evening. In the morning read what is done and what was checked.</b></p>

<p align="center">
  <a href="https://github.com/XXX1694/usta/releases/latest"><img src="https://img.shields.io/github/v/release/XXX1694/usta?style=flat-square&color=2fd3c1&label=download" alt="Download the latest version"></a>
  <img src="https://img.shields.io/badge/macOS-Apple%20Silicon-18181b?style=flat-square&logo=apple" alt="macOS, Apple Silicon">
  <a href="#license"><img src="https://img.shields.io/badge/license-MIT%20or%20Apache--2.0-18181b?style=flat-square" alt="MIT, Apache-2.0"></a>
  <a href="https://github.com/XXX1694/usta/tree/stats"><img src="https://raw.githubusercontent.com/XXX1694/usta/stats/today.svg" alt="How many people use Usta today"></a>
</p>

<p align="center">A Mac app around your own Claude Code. The queue works without you and without the window; by day the same window holds the chat, the diff and the way to the merge. <a href="https://github.com/XXX1694/usta/releases/latest/download/Usta.dmg">Download it</a>, open it and press <i>See a demo</i>: one minute, without an account.</p>

![A full queue in the evening, then the morning: what is done, what was checked and what fell](docs/screens/night.gif)

**The night and the morning.** Put tasks in a queue and go: agents do them two at a time, each in its own copy of the project, and leave a fifth of your plan to you. In the morning Home shows every task as a bar from the evening to now: what is done, what was checked, what was not and why something stopped.

![The diff of four files is read and committed](docs/screens/commit.gif)

**Read, then committed.** The diff stands beside the chat, you press Commit, and the next step is Push.

![The pointer runs along the line under the head of a chat and leads to an earlier message and its edits](docs/screens/line.gif)

**The line of work.** Every message is a dot. Point to read it, click to go there and see its edits.

![Commit, push, a pull request, its checks and the merge in one panel](docs/screens/pr.gif)

**Up to the merge.** Commit, push, open the pull request, wait for its checks and merge, in one place.

## What you get

- **Home.** Who needs you, who works and what is ready, across all your projects, in plain words. Every session is an island of its own, in one of three lanes, and a pill in the strip on top of the window. A thin bar at the bottom of the window keeps the rest in sight: the branch, the checks, who needs you, how much of your plan is used. An answer that ends with a question says "Asks you", not "Ready".
- **A chat you can read.** What the agent did is one quiet line, what it asks is a card you answer on the spot. Enter puts your next message into a queue, ⌘Enter sends it into the turn that runs. The agent is your real Claude Code, and Usta sends it only what you wrote or put in the queue yourself, `continue` when a task of the queue goes on after a pause, and the log of a failed check when you asked it to mend a pull request.
- **Your voice.** Press ⌘D in any field of plain text and speak: the words appear while you talk. Press again and they stay; nothing is sent. English, Russian or Kazakh is recognized by itself, on this Mac. So far it was proven on recorded speech, not with a live microphone.
- **The line of work.** Under the head of a chat every message of yours is a dot, and its shape says what came of it: edited, checks passed, checks failed, committed. Point at a dot to read the message, click to go there, lead along the line to walk through the whole talk.
- **Changes.** The diff of a session, a comment on any line, commit, push, and the pull request up to its merge: its checks, the log of a failed one and the comments stand in the same place. Press a line, and you see the message it came from. A failed check is mended by Claude when you ask. Agents that work side by side get a worktree each and, if you like, a database of its own. Text that is not saved goes into the commit, a conflict says which lines a choice drops, and what was merged comes into the folder of the project with one press.
- **Code.** The files of a project open beside the chat: tabs, search and replace, hints from the language servers you already have, Vim keys if you like. You see what the agent writes as it writes it, and a merge conflict is settled right there.
- **Preview.** iPhone simulators, Android emulators and web pages, live inside the window. Touch the screen, and the agent waits. Point at an element, and it goes into your message. A real phone, on a cable or in the same Wi-Fi, runs the project too: an Android phone shows its screen and takes touches, an iPhone on a cable shows its screen, only to look at, and gives its log.
- **Services.** The Docker services of a project and the logs of your servers stand beside the app. One press puts an error into the message for Claude.
- **Knowledge.** Everything Claude reads before your first word: rules, memory, skills. You see which rules quarrel and mend them right there, and what the tools of your MCP servers cost in tokens. A message of yours becomes a rule with one press.
- **Checks.** Your own commands run after every turn, only those you approved.
- **Looking over.** ⌘⇧A leads through everything that waits for you, one after another. A screen shows how it looked before and after, and a check that fell names the message after which it broke.
- **Several ways.** Give one task to two, three or four agents at once, compare what came out and keep one.
- **The phone.** Send a session to your phone and answer from there.
- **The night.** Put tasks in a queue, close the window and go. Agents work without it, two at a time, and leave a fifth of your plan to you. In the morning Home says what is done, what was checked and what failed. A task can come back on a schedule. The Mac stays awake for them while its lid is open; with the lid closed, or on a battery under 20 %, the queue waits. A switch in Settings asks macOS to go on with the lid closed while the Mac is plugged in. It is off, and nobody has proven it on a real MacBook yet.
- **Back to here.** Every message of yours leads back to the files as they were before it. What you changed yourself stays.
- **Trouble in plain words.** No network, a used up plan, a lost sign-in: what happened, and the next step on a button.

*Usta* is Kazakh for a master craftsman. It is open source, early and changing fast. All keys are in [docs/KEYS.md](docs/KEYS.md), and you can change them.

## Download

[**Usta.dmg**](https://github.com/XXX1694/usta/releases/latest/download/Usta.dmg), for macOS 13 or newer on Apple Silicon.

1. Open the file and drag Usta into Applications.
2. Open Usta. If Claude Code is missing or signed out, Usta sets it up with you.

All versions are in [Releases](https://github.com/XXX1694/usta/releases), what changed is in the [changelog](CHANGELOG.md).

**To remove it**, open Settings → Projects and press Remove, then drag the app to the Trash. Remove says first what becomes of your `.claude/settings.local.json`. In a project that a version after 0.11.0 was added to, a file that stood there before Usta comes back byte for byte, a file Usta made goes, and so does the line Usta added to `.git/info/exclude`. In a project an earlier version was added to, Usta's lines leave the file, the rest stays letter for letter, and the line in `.git/info/exclude` stays unless you press With that line, because nobody can tell whether it is yours. Usta's lines leave every worktree of the project in the same step, whoever made it, and the line stays only while a worktree still holds a settings file: one of yours, or one Usta cannot read. A folder that git still lists as a worktree of the project although it is another project by now is named and left alone. A settings file that is a link is never changed, and into one that may only be read Usta never begins to write. Your history stays in `~/Library/Application Support/Usta`, the log in `~/Library/Logs/Usta`, and the worktrees of agents in `~/.ade/worktrees` until you delete them. The checkpoints of sessions and the patches of changes you discarded lie in `.git/usta` of a project: Remove deletes that folder too, last, and says so first, because it cannot be undone and Go back to here stops working for the messages written until then. The folder stays while git or an agent is at work there, and Remove takes it the next time. It also stays, and Remove tells you so, when something lies in it that Usta did not put there or when nothing proves that the git folder belongs to the project. A worktree may hold work nobody merged. Before that press ⌘Q and choose Stop all and quit: agents work without the window, also after the app is in the Trash. If it is gone already, quit `usta-host` in Activity Monitor.

## Requirements

- A Mac with Apple Silicon and macOS 13 or newer.
- [Claude Code](https://claude.com/claude-code) with your own account. The demo runs without it.
- For parts you may not need: Google Chrome for web pages, Xcode for iPhones and their simulators, the Android SDK for Android phones and emulators, `gh` or `glab` for pull requests, Docker for services, a language server for hints in the code. Usta says what is missing.

## What leaves your Mac

Usta has no server and no account. Of what it counts, one thing leaves your Mac: how many people use it, and you can switch that off.

- At every start and every four hours it asks GitHub whether a newer version is out, loads it from there and puts it in place when you quit and nobody works. You can switch both off in Settings.
- It opens an empty connection to `api.anthropic.com` to see whether Claude can be reached, and sends nothing over it.
- On a day you use it, Usta downloads [a tiny file](https://github.com/XXX1694/usta/releases/tag/usage) from GitHub: `day.txt` once a day, `week.txt` once a week, `month.txt` once a month, `first.txt` once ever, and one file named after the version of Usta, once for each version you run. GitHub counts the downloads, and [the numbers](https://github.com/XXX1694/usta/tree/stats) are open to everybody. The request has no name and no ID in it. GitHub sees your network address, as with any download, and Usta never gets it. Usta says so before it counts you for the first time, and a build of your own is never counted. Settings → Usta → Count me in the open counter switches it off, and then not one request is made.
- When you speak to it for the first time, Usta loads a language pack of 30 to 40 MB from `huggingface.co`. What you say stays on this Mac.
- About the pull requests of your sessions it asks GitHub or GitLab through your own `gh` or `glab`, and writes there only when you press a button.
- Claude Code talks to Anthropic as it always does, and shows a session on your phone the same way if you sent it there. Another agent talks to its own company.
- A report about a problem is a text you see and post yourself. Usta only fills in the form on GitHub, without keys and home folders: its text reaches GitHub when the page opens.

Your sessions are kept in a file on this Mac. Two more things are kept there and go nowhere: how many times a week you opened each of fourteen parts of Usta (New task, which is the form that puts a task into the queue, Preview, Editor, Send to phone, Device board, Voice, Variants, Changes, Terminal, Team, Commits, Files, Services and Command palette), and what you answered when Usta asked, at most once a week, what was in the way. Settings → Only on this Mac names the same fourteen, shows both, copies them when you want to share them yourself, stops the counting, forgets the numbers, forgets one answer or all of them, and switches the question off. The last eight weeks and the last 52 answers are kept; older ones leave by themselves. Adding a project writes lines into its `.claude/settings.local.json`, so that Claude Code tells Usta on this same Mac what it does, and one line into `.git/info/exclude`, so that git does not show that file. Usta keeps the lines up to date when Claude Code is started there. After Settings → Projects → Remove it writes nothing there by itself and keeps no checkpoints of sessions until you install the hooks again: the row in Settings, the page of a project and its menu all offer that. Only two things still go into `.git/usta` there: the patch of a change that is discarded through Usta, so that it can be brought back, and what a merge made through Usta needs while it runs. With *Work with the lid closed* switched on, Usta changes one thing in macOS while an agent works: a closed lid no longer brings sleep. That needs no password and installs nothing, and a restart of the Mac undoes it.

## Known limits

- Codex runs in a terminal tab, it has no chat here. Gemini CLI has one.
- Nobody has tried Usta with a phone in the hand or with a real sign-in to Gemini yet. If something is wrong there, [tell us](https://github.com/XXX1694/usta/issues).
- Live phones were proven with one iPhone simulator (iOS 26.4) and one Android emulator (API 35). Real phones were tried only against pretended tools so far, never with one in the hand. The screen of a real Android phone is a live video when scrcpy is installed on your Mac, and a row of screenshots without it. A real iPhone runs the project, gives its log and its crashes, and on a cable shows its screen slowly; it takes no touches here. An agent uses only a phone you chose, only the app of this project, and changes something on it only after your yes.
- The live picture of a simulator uses private parts of Xcode, and a new Xcode can break it. Usta then says so and shows a slower picture.

## Build

Needs Rust 1.100 or newer and Xcode.

```sh
cargo run -p ade-ui
cargo run -p ade-ui -- --demo
cargo run -p ade-ui -- --data /tmp/try.db ~/code/app
./scripts/bundle-macos.sh
```

How to take part is in [CONTRIBUTING.md](CONTRIBUTING.md). The parts of the program are in [docs/CRATES.md](docs/CRATES.md), the rules of a change in [CLAUDE.md](CLAUDE.md), the idea of the product in [docs/VISION.md](docs/VISION.md).

<h2 id="license">License</h2>

[Apache 2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT), as you like. What you contribute is licensed the same way. The fonts JetBrains Mono and Manrope are under the SIL Open Font License 1.1. The crate [nucleo-matcher](https://crates.io/crates/nucleo-matcher) inside is under the Mozilla Public License 2.0 and unchanged, its source is there. The logos of other products belong to their owners ([notice](crates/ade-ui/assets/brands/NOTICE.md)).
