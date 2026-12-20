# Usta

**A native, GPU-accelerated agentic development environment built around your own Claude Code.**

`0.1.0-beta` · macOS on Apple Silicon · Rust and GPUI Kit · early and changing fast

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
| `⌘K` | Command palette |
| `⌘N` | New session |
| `⌘,` | Settings |
| `⌘⇧G` | Changes |
| ``⌃` `` | Terminal |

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

There is no license file yet.
