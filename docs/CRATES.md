# Crates

| Crate | Responsibility |
| - | - |
| `ade-core` | Domain models, trace events, sessions, SQLite persistence, the event bus |
| `ade-ui` | The GPUI Kit desktop app; the only crate that depends on `gpui-kit` |
| `ade-terminal` | Embedded PTY, terminal grid model, agent dock sessions |
| `ade-host` | The program that keeps terminals and agents alive without a window, and runs the queue |
| `ade-bridge` | Claude Code bridge: hook endpoint and installer, status line, transcript tailing, activity mapping |
| `ade-git` | Status, diffs, stage, commit, revert, worktree pool |
| `ade-project` | Stack detection, project profiles, agent kit, checks through the Stop hook |
| `ade-mcp` | Built-in MCP server and screenshot gatekeeper |
| `ade-devices` | iOS Simulator, Android emulator, web page: live picture, touch, reading the screen |
| `ade-board` | Scenarios, the runner of the device board, reports |
| `ade-files` | Files of the code editor: open and save without spoiling them, unsaved text, the race with the agent |
| `ade-release` | The update of Usta: the offer of GitHub, the download, the proof of who signed it, the swap |
| `ade-vim` | Vim as a machine of keys: takes a key and a text, answers with an edit, a cursor and a wish |
| `ade-voice` | Dictation: the microphone, on-device recognition while one speaks and the language that is heard (TinyASR); language packs downloaded on demand |
| `ade-words` | Every word a person reads, in all languages side by side, and numbers, dates and sizes in words |
| `ade-bench` | Tasks that compare bare Claude Code with Usta; not part of the app |
| `ade-draw` | Drawings in the chat without GPUI: the model, Mermaid, SVG cleaning, the layout, charts |
| `ade-forge` | Pull requests, checks and issues of GitHub and GitLab, read and written through the person's own `gh` and `glab` |
| `ade-acp` | Other agents over the Agent Client Protocol: their start, their talk, their questions and what they did |
| `ade-lsp` | Language servers of the code editor: the recipes, the processes, the questions and the answers |
| `ade-services` | Services and databases of a project: containers, ports, logs, compose files, and what is dangerous to do |
| `ade-small` | Small jobs for a model of Ollama on this Mac: the client, the jobs, their limits |

## Development

```sh
cargo fmt --all
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p ade-ui -- --smoke
```

The rules every change follows are in [CLAUDE.md](../CLAUDE.md). The product and its look are described in [VISION.md](VISION.md), the phases in [ROADMAP.md](ROADMAP.md), what is open now in [PROGRESS.md](PROGRESS.md), the decisions and measurements of every release in [history/](history/README.md). [SCENARIOS.md](SCENARIOS.md) lists what can go wrong and what a person sees then, [HARNESS.md](HARNESS.md) what Usta costs and gains beside bare Claude Code.
