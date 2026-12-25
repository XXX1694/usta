<p align="center">
  <img src="assets/icon/usta-alive.svg" width="200" alt="The mark of Usta: an eagle's head that is typed line by line, then its eye lights up">
</p>

<h1 align="center">Usta</h1>

<p align="center"><b>A native, GPU-accelerated agentic development environment built around your own Claude Code.</b></p>

<p align="center">
  <a href="https://github.com/XXX1694/usta/releases/latest"><img src="https://img.shields.io/github/v/release/XXX1694/usta?style=flat-square&color=2fd3c1&label=download" alt="Download the latest version"></a>
  <img src="https://img.shields.io/badge/macOS-Apple%20Silicon-18181b?style=flat-square&logo=apple" alt="macOS on Apple Silicon">
  <img src="https://img.shields.io/badge/Rust-1.100-18181b?style=flat-square&logo=rust" alt="Rust 1.100">
  <a href="#license"><img src="https://img.shields.io/badge/license-MIT%20or%20Apache--2.0-18181b?style=flat-square" alt="MIT or Apache-2.0"></a>
</p>

<p align="center">Early and changing fast.</p>

![Home: every session in attention order](docs/screens/home.png)

*Usta* is Kazakh for a master craftsman. It does not replace your agent. The brain is your real, interactive Claude Code CLI running in an embedded terminal; Usta surrounds it with what you need to steer several agents at once: an overview across projects, a chat that says in plain words what was done, git review, live devices you can use, and deterministic checks. It watches the agent through Claude Code hooks, the status line, the transcript and git, and never types into an agent session on its own.

**New here?** [Download](#download) it, open it, and press *See a demo*: sample projects in a window of their own, without an account.

## What you get

- **A first start that ends in an answer.** Usta finds Claude Code and your account. What is missing it installs or opens with one click, in a terminal you can watch. Choose a folder, and the chat is open with three first tasks.
- **Home.** One sentence says how many sessions need you. Under it stands the first question, large, and you answer it there with a key or a click. Below are the others who wait, then who works, then what is ready, across all your projects. Each says in plain words what it does, and the sidebar keeps those that need you apart from those that work.
- **Session.** A page to read: what you said, what the agent answered, and between them quiet lines of what it did. Several agents are one line that names those at work and opens in place, each called by what it is: *Builder 2*, *Tester*. Permission, question and plan cards show the whole request and are answered right there.
- **Team.** When an agent starts others, a tree shows who started whom, who works, who waits and why one stopped, and the same agents as bars show when. Replay plays the whole work again.
- **Commits.** The tree of branches and merges in the sidebar, live. The branch you are on is always in sight, the commits of an agent at work are turquoise, and it says in words what is on GitHub.
- **Changes.** Git status and per-file diffs, unified or side by side. Commit in one click under the name of the task, and the button itself says when it is done; stage, revert with a backup, open a pull request, comment on a line. A worktree pool keeps parallel agents apart.
- **Preview.** The iOS Simulator, the Android emulator and web pages as live screens inside Usta. Touch, scroll and type in them. The agent's cursor shows what it does there; touch the screen or press Take over, and the agent waits.
- **Device board.** What the agent checked once becomes a scenario, a readable file in your project. It runs without a model on several devices at once, in light and dark, with large text or in another language, and the report shows where they part.
- **Checks.** Project checks run after every agent turn, and only commands you approved.
- **Terminal.** Real terminals per session, for your own commands. Claude Code runs behind the chat; its own screen comes when it asks something there, or by `Agent terminal` in the palette.
- **Tools for the agent.** A built-in MCP server for devices, web pages, checks and scenarios. The agent reads screens as text; screenshots are rationed.
- **Trouble in plain words.** No network, a used up plan, a lost sign-in, a damaged file: Usta says what happened and offers the next step on a button. A merge that would touch your unsaved changes is refused before git starts.
- **The night.** `⌘⇧N` puts a task in the queue: what to do, in which project, how to check it, after what. Close the window and go: two agents work at a time, each in a worktree of its own, and the last fifth of your plan stays yours. A used up limit ends, and the queue goes on once. An agent that falls goes on once, then it is left with the reason. A question waits for you; Usta answers none. The Mac stays awake while they work, with the lid open.
- **The morning.** Home says it in one sentence: how many are done, how many of them were checked, what failed. Each task has its result, its time, its price and a button to its diff. What nobody checked is called not checked.
- **Go back to here.** Every message of yours leads back to the files as they were before it, with a list first. What you changed yourself stays, and the way back can be undone.
- **New session.** It begins with the task: write what Claude should do and press Enter.
- **Quiet.** A black, flat window with few words, its text from 90 to 130 %. Turquoise is the agent, amber is what waits for you. A window where nothing happens draws no frames, and Reduce motion stills the rest.

Usta is open source and needs no paid service of its own. What a model is not needed for runs without one.

![A team at work: who called whom, who works, who waits, who is done](docs/screens/team.png)

![A session at work, with a live phone in Preview](docs/screens/session.png)

<p align="center"><img src="docs/screens/commits.png" width="264" alt="The tree of commits: my branch on top, turquoise where an agent works"></p>

## Download

[**Usta.dmg**](https://github.com/XXX1694/usta/releases/latest/download/Usta.dmg), for macOS 13 or newer on Apple Silicon. Rust is not needed.

1. Open the file and drag Usta into Applications.
2. Open Usta. It is signed with a Developer ID and checked by Apple.

**To remove Usta**, open Settings → Projects in it and press Remove: its lines leave the Claude settings of all your projects. Then drag the app to the Trash. What stays until you delete it yourself: the history and its copies in `~/Library/Application Support/Usta`, the log in `~/Library/Logs/Usta`, the worktrees of agents in `~/.ade/worktrees`, which may hold work nobody merged, and in each project the folder `.git/usta`, where Usta keeps what it can bring back. Lines that were not removed do nothing without Usta.

The file is built from the code of `beta` by `scripts/bundle-macos.sh`, signed and sent to Apple when a version is released; all of them are in [Releases](https://github.com/XXX1694/usta/releases), with what changed in [`CHANGELOG.md`](CHANGELOG.md).

## Requirements

- macOS on Apple Silicon.
- Claude Code (`claude`) for real sessions. `--demo` runs without it.
- Optional, each for its own part; Usta says what is missing:
  - Google Chrome for web pages.
  - Xcode for the iOS Simulator, and [AXe](https://github.com/cameroncooke/AXe) (`brew install cameroncooke/axe/axe`) for the agent's hands on it.
  - The Android SDK with an emulator for Android.
  - `codex` for Codex sessions.

## Build and run

Needs Rust 1.100 or newer and Xcode.

```sh
cargo run -p ade-ui                           # your sessions
cargo run -p ade-ui -- --demo                 # a scripted demo feed: no agent, nothing stored
cargo run -p ade-ui -- --data /tmp/try.db ~/code/app   # another store, with a project folder added
./scripts/bundle-macos.sh                     # Usta.app and a disk image in target/bundle
```

Sessions are kept in `~/Library/Application Support/Usta/usta.db`; before an update changes it, Usta puts a copy in `copies/` beside it and keeps the three last ones. What went wrong inside Usta is in `~/Library/Logs/Usta`. Adding a project writes Claude Code hooks into that project's `.claude/settings.local.json`; they report to a socket in Usta's own folder that only your account can open. `cargo run -p ade-ui` keeps agents alive without a window only when `usta-host` lies beside it: `cargo build -p ade-host`. `USTA_HOST=0` runs them inside the window, as before 0.7.0.

| Keys | Does |
| - | - |
| `⌘K`, `⌘⇧P`, `⌘P`, `⌘⇧F` | Command palette: sessions, projects, commands |
| `⌘N` | New session |
| `⌘⇧N` | New task for the queue |
| `⌘1` … `⌘9` | The first to ninth session in the sidebar |
| `⌃Tab`, `⌘⇧]` / `⌃⇧Tab`, `⌘⇧[` | Next / previous session |
| `⌘U`, `⌘V` | Add files to the message, paste a picture |
| `⌘+`, `⌘−`, `⌘0` | Larger, smaller, usual text |
| `⌘B` / `⌘J` | Sidebar / side panel |
| `⌘R` / `⌘.` | Run / stop the project |
| ``⌃` `` / ``⌃⇧` `` | Terminal / new terminal tab |
| `⌘⇧D` | Device board |
| `⌘⇧A` | The next session that needs you |
| `⌘⇧G` | Commit |
| `⌘⇧T` | The team |
| `⌘⇧.` | Stop the agent |
| `⌘,` | Settings, with every shortcut |

## Workspace

| Crate | Responsibility |
| - | - |
| `ade-core` | Domain models, trace events, sessions, SQLite persistence, the event bus |
| `ade-ui` | The GPUI Kit desktop app; the only crate that depends on `gpui-kit` |
| `ade-terminal` | Embedded PTY, terminal grid model, agent dock sessions |
| `ade-bridge` | Claude Code bridge: hook endpoint and installer, status line, transcript tailing, activity mapping |
| `ade-git` | Status, diffs, stage, commit, revert, worktree pool |
| `ade-project` | Stack detection, project profiles, agent kit, checks through the Stop hook |
| `ade-host` | The program that keeps terminals and agents alive without a window, and runs the queue |
| `ade-mcp` | Built-in MCP server and screenshot gatekeeper |
| `ade-devices` | iOS Simulator, Android emulator, web page: live picture, touch, reading the screen |
| `ade-board` | Scenarios, the runner of the device board, reports |
| `ade-words` | Every word a person reads, in all languages side by side, and numbers, dates and sizes in words |
| `ade-bench` | Tasks that compare bare Claude Code with Usta; not part of the app |
| `ade-draw` | Drawings in the chat without GPUI: the model, Mermaid, SVG cleaning, the layout, charts |

## Development

```sh
cargo fmt --all
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p ade-ui -- --smoke    # opens the window, draws one frame, prints SMOKE_OK
```

The rules every change follows are in [`CLAUDE.md`](CLAUDE.md). The product and its look are described in [`docs/VISION.md`](docs/VISION.md), the phases in [`docs/ROADMAP.md`](docs/ROADMAP.md), and the live state, decisions and measurements in [`docs/PROGRESS.md`](docs/PROGRESS.md). [`docs/SCENARIOS.md`](docs/SCENARIOS.md) lists what can go wrong and what a person sees then, [`docs/HARNESS.md`](docs/HARNESS.md) what Usta costs and gains beside bare Claude Code. Changes per version are in [`CHANGELOG.md`](CHANGELOG.md).

## Known limits

- Codex runs in the terminal tab; its chat is not built.
- Live devices were proven with one iPhone simulator (iOS 26.4, Xcode 26.4.1) and one Android emulator (API 35). iPads, other versions and several simulators or emulators at once have not been tried. Physical phones are not supported.
- The live picture of a simulator uses private parts of Xcode, which a new version can change. Usta then says so and falls back to a slower picture.
- The queue works while the Mac is awake: with the lid closed or the Mac shut down it waits. On a battery under 20 % no new task starts.
- `usta-host` runs as long as somebody works there. Quitting Usta asks whether to leave them working or to stop all.
- macOS notifications appear only when Usta runs from the app bundle.
- A database from before live devices may hold text that an agent typed on a device, passwords too. Delete those sessions if that matters to you.

## License

Usta is licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT license](LICENSE-MIT), at your option. Unless you state otherwise, any contribution you intentionally submit for inclusion in Usta, as defined in the Apache-2.0 license, is dual licensed as above, without any additional terms or conditions.

The bundled JetBrains Mono font (`crates/ade-ui/assets/fonts`) and Manrope, used only in the link preview (`assets/social/fonts`), are under the SIL Open Font License 1.1. The stack logos come from devicon (MIT License) and simple-icons (CC0 1.0) and remain trademarks of their owners (`crates/ade-ui/assets/brands/NOTICE.md`).
