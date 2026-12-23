# The harness of Usta

Everything Usta puts around Claude Code: what the orchestrator is told, the agents, the hooks, the tools, the checks, the context and the recovery after a failure. The rule of this document: **nothing stays without a measurement**. A change that brought nothing on the bench is taken back and written down below.

## How it is built

| Part | Where | What it does |
| - | - | - |
| Instructions for the main agent | `crates/ade-ui/src/terminals/orchestrator.txt` | Added to the system prompt of a session that orchestrates |
| Agents of the library | `crates/ade-project/library/agents` | Suggested for a project, copied only when the person accepts |
| Hooks | `crates/ade-bridge/src/install.rs`, `forwarder.rs` | `notify` watches and never blocks, `guard` is asked before a command or an edit, `ask` waits for a person or for the checks |
| Checks | `crates/ade-project/src/gates.rs`, `gates/`, `crates/ade-bridge/src/engine/gates.rs` | Run when the main agent stops |
| Facts after compaction | `crates/ade-bridge/src/engine/brief.rs` | What Usta knows, once, in at most 1,500 characters |
| Circles | `crates/ade-bridge/src/engine/loops.rs` | Notices without a model that the agent repeats itself |
| Tools | `crates/ade-mcp` | Devices, pages, drawings; loaded by Claude Code only when needed |
| The bench | `crates/ade-bench` | Ten small tasks with a hidden check |

## The bench

```
cargo run -p ade-bench -- list
cargo run -p ade-bench -- prove
./scripts/bench-before.sh 798ee1d <file for the old program>
cargo run -p ade-bench -- run --out <folder> --before <that file> --tasks open --variants bare,before,after
cargo run -p ade-bench -- report <folder>
```

- Every run gives the real `claude -p` a task in a fresh repository under `~/.cache/usta-bench`. When the agent has stopped, a check it never saw judges a copy of the repository.
- `bare` is Claude Code alone. `before` is the harness of `798ee1d`: its own program, built from that commit. `after` is this commit; `after:<trial>` switches one trial on.
- The person's plugins, connectors, memory and settings stay out (`--setting-sources project,local`, `--strict-mcp-config`). Model `opus` (Opus 5.6), effort `high`, mode `auto`, as Usta starts a new session.
- The variants with Usta run the real bridge, hooks, tools, suggested agents and checks. Nobody is there to answer, so a permission card is denied, as in `claude -p` itself.
- The price is what Claude Code reports, subagents included. `live-runs.log` beside the folder counts live runs and stops at 90.
- Seven tasks are open, three are closed: nobody tunes on those, they run once, at the end.

## Facts about Claude Code 2.1.357 the harness relies on

From the documentation, read on 2026-12-23, unless a line says seen.

- `additionalContext` is taken from `SessionStart`, `UserPromptSubmit`, `PreToolUse`, `PostToolUse`, `PostToolUseFailure`, `SubagentStart`, `Stop` and `SubagentStop`, at most 10,000 characters each. It is saved in the transcript, so a resumed session has it already.
- `totalTokens` and `usage` in the answer of the `Agent` tool cover the last request of the subagent only, and a background launch has none. What a subagent really cost is in `cost.total_cost_usd` of the status line.
- The order of models for a subagent: the call, the agent's file, `CLAUDE_CODE_SUBAGENT_MODEL`, the main agent's model. Agent files also take `effort`, `maxTurns`, `skills`, `omitClaudeMd`.
- `--fallback-model` works in an interactive session, for one turn, with up to three models. Limits of the plan, sign-in and network errors do not trigger it.
- Tools of MCP servers are loaded on demand by default; server instructions are cut at 4,096 characters (Usta's are 2,046).
- The prompt cache is lost by another model, by compaction and by an upgrade. Since Opus 5.5 it survives a change of effort. Edits of CLAUDE.md, permission modes, subagents and deferred tools keep it. `--append-system-prompt` is recorded with the conversation: a resumed session keeps the old text until it is compacted.
- `/rewind` follows the file tools of the main agent. Files changed only by a command or by a subagent are usually not brought back.
- `SendMessage` to a named subagent works without `CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS`; with it, a named subagent becomes a teammate, and the documentation says teams use significantly more tokens.

## Measurements

(filled in as the rounds go)
