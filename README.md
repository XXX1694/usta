<p align="center">
  <img src="assets/icon/usta-alive.svg" width="200" alt="The mark of Usta: an eagle's head that is typed line by line, then its eye lights up">
</p>

<h1 align="center">Usta</h1>

<p align="center"><b>A native, GPU-accelerated agentic development environment built around your own Claude Code.</b></p>

<p align="center">
  <a href="https://github.com/XXX1694/usta/releases/tag/v0.1.0-beta"><img src="https://img.shields.io/badge/version-0.1.0--beta-2fd3c1?style=flat-square" alt="Version 0.1.0-beta"></a>
  <img src="https://img.shields.io/badge/macOS-Apple%20Silicon-18181b?style=flat-square&logo=apple" alt="macOS on Apple Silicon">
  <img src="https://img.shields.io/badge/Rust-1.100-18181b?style=flat-square&logo=rust" alt="Rust 1.100">
  <a href="#license"><img src="https://img.shields.io/badge/license-MIT%20or%20Apache--2.0-18181b?style=flat-square" alt="MIT or Apache-2.0"></a>
</p>

<p align="center">Early and changing fast.</p>

![Home: every session in attention order](docs/screens/home.png)

*Usta* is Kazakh for a master craftsman. It does not replace your agent. The brain is your real, interactive Claude Code CLI running in an embedded terminal; Usta surrounds it with what you need to steer several agents at once: an overview across projects, a human-language activity feed, git review, live previews and deterministic checks. It watches the agent through Claude Code hooks, the status line, the transcript and git, and never types into an agent session on its own.

## What you get

- **Home.** Every session across your projects in attention order: *Needs you*, *Working*, *Ready for review*, *Idle*.
- **Session.** What the agent did, in plain words: each turn is one block, repeated reads and edits fold into one row, code is highlighted. Permission and question cards are answered right from the window, and the composer sends your reply to the agent's terminal.
- **Changes.** Git status and per-file diffs, unified or side by side, with syntax highlighting. Stage, commit, revert with a backup, open a pull request, comment on a line. A worktree pool keeps parallel agents apart.
- **Preview.** Web pages through headless Chrome, Android through `adb`, a live frame and a QA card.
- **Terminal.** Real PTYs on the alacritty grid model, docked per session.
- **Checks.** Project checks run after every agent turn through the Stop hook, and only commands you approved.
- **Tools for the agent.** A built-in MCP server with 15 tools and a screenshot gatekeeper.
- **Alive, not loud.** One turquoise accent, embers that flicker while an agent works, and a faint background of code that pulses and answers the mouse. Reduce motion stills all of it, and a window with nothing to show draws no frames.

![A session at work, with its changes](docs/screens/session.png)

## Requirements

- macOS on Apple Silicon.
- Rust 1.100 or newer.
- Claude Code (`claude`) for real sessions. `--demo` runs without it.
- Optional: Google Chrome for web previews, the Android SDK (`adb`) for Android, `codex` for Codex sessions.

## Build and run

```sh
cargo run -p ade-ui                           # your sessions
cargo run -p ade-ui -- --demo                 # a scripted demo feed: no agent, nothing stored
cargo run -p ade-ui -- --data /tmp/try.db ~/code/app   # another store, with a project folder added
```

Sessions are kept in `~/Library/Application Support/Usta/usta.db`. Adding a project writes Claude Code hooks into that project's `.claude/settings.local.json`; they report to a local endpoint on `127.0.0.1` that checks a token.

| Keys | Does |
| - | - |
| `⌘K`, `⌘⇧P`, `⌘P` | Command palette |
| `⌘N` | New session |
| `⌘1` … `⌘9` | The first to ninth session in the sidebar |
| `⌃Tab`, `⌘⇧]` / `⌃⇧Tab`, `⌘⇧[` | Next / previous session |
| `⌘⇧F` | Search the sessions |
| `⌘B` / `⌘J` | Sidebar / side panel |
| `⌘R` / `⌘.` | Run / stop the project |
| ``⌃` `` / ``⌃⇧` `` | Terminal / new terminal tab |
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
| `ade-mcp` | Built-in MCP server and screenshot gatekeeper |
| `ade-devices` | Web preview, Android emulator, iOS Simulator |

## Development

```sh
cargo fmt --all
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p ade-ui -- --smoke    # opens the window, draws one frame, prints SMOKE_OK
```

The rules every change follows are in [`CLAUDE.md`](CLAUDE.md). The product and its look are described in [`docs/VISION.md`](docs/VISION.md), the phases in [`docs/ROADMAP.md`](docs/ROADMAP.md), and the live state, decisions and measurements in [`docs/PROGRESS.md`](docs/PROGRESS.md). Changes per version are in [`CHANGELOG.md`](CHANGELOG.md).

## Known limits in 0.1.0-beta

- Codex runs in the terminal tab; its chat feed is not built yet.
- The iOS device tools need AXe and have not met a real simulator yet.
- Device previews refresh about every 0.7 s; smooth streams are not built.
- macOS notifications appear only when Usta runs from an app bundle, and there is no `.app` packaging yet.

## License

Usta is licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT license](LICENSE-MIT), at your option. Unless you state otherwise, any contribution you intentionally submit for inclusion in Usta, as defined in the Apache-2.0 license, is dual licensed as above, without any additional terms or conditions.

The bundled Manrope and JetBrains Mono fonts are under the SIL Open Font License 1.1 (`crates/ade-ui/assets/fonts`). The stack logos come from devicon (MIT License) and simple-icons (CC0 1.0) and remain trademarks of their owners (`crates/ade-ui/assets/brands/NOTICE.md`).
