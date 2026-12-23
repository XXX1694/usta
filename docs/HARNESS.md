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

## Measurements without a model

Taken on the owner's Mac (14 cores, 48 GB) on 2026-12-23.

**How long a hook holds the agent** (`ade-bench hooks`, 60 calls each):

| Hook | Median, ms | 95 of 100, ms |
| - | - | - |
| An event nobody waits for | 14 | 17 |
| Before a command or an edit | 15 | 28 |
| Before a message, the files are kept (400 files) | 118 | 289 |
| At the start of a session or a subagent | 15 | 17 |

**A frozen Usta.** Before, every command and edit waited 10 s for it, and a permission or the checks up to an hour. Now a guard gives up after 3 s and then rests for 30 s. A long question looks every 10 s whether Usta is alive and goes back to the terminal after three looks without an answer; a person may still take an hour to answer (`crates/ade-bridge/tests/stalled.rs`).

**What Usta puts into the context.** The first request of a bare agent is about 20,800 tokens, with the old harness 22,400. The descriptions of the 24 tools are 20,500 characters, about 5,100 tokens, and Claude Code loads them only when a tool is looked for; the server instructions are 2,046 characters.

**When to compact.** Computed, not run: the growth of the context in the owner's six long sessions of this repository (4,164 requests of the main agent, read from the transcripts) was replayed with the prices Claude Code itself counts with for Opus 5.6 (4 / 20 / 0.20 / 8 dollars for a million tokens of input, output, cache read and cache write; they give the bill of the runs on the bench to the cent). A compaction costs one reading of the context, a summary of 6,000 tokens and 20,000 tokens read anew.

| Compaction at | Cost of the context, $ | Compactions |
| - | - | - |
| 967,000 (usual) | 538 | 11 |
| 600,000 | 371 | 20 |
| 400,000 | 298 | 32 |
| 300,000 | 259 | 47 |
| 200,000 | 231 | 81 |
| 150,000 | 226 | 124 |
| 100,000 | 252 | 263 |

What it does to the quality of the work was not measured: the tasks of the bench end below 100,000 tokens, the least `--autocompact` takes. So the usual threshold stays, and `compact_at` in the settings file sets another one.

## The ideas of Antigravity

Its documentation (`antigravity.google/docs/llms.txt` and the pages it lists) was read on 2026-12-23. The app was not installed and nothing here compares the two.

| In Antigravity | In Usta | Decision |
| - | - | - |
| `/plan`: explores, asks, writes a plan that waits for approval | Plan mode of Claude Code and Usta's plan card. The open steps come back after compaction and at resume (`brief.rs`), so an approved plan is not forgotten | Was there, completed |
| Orchestrator: a strong model plans and reviews, a fast one builds, two failed checks give the turn back to the planner | The lead on the session's model, the implementer on Sonnet. After two fixes that did not help, the instructions, the implementer and the checks all say: stop, write down what is known, look for the cause anew | Taken |
| `/swarm`: named workers, one verifier for two to four of them, a shared board, sleepers cost nothing, a monitor when all go quiet | Workers and `SendMessage` of Claude Code, a reviewer only from two workers up or for a risky change. A silent subagent is noticed without a model. No board: the lead waits for all and judges once, because every message wakes a model | Taken in part |
| `/teamwork`, `/boost`: long pipelines of critics and auditors | Nothing. Every further agent reads the project anew, and on the bench even the second one cost more than it brought | Not taken |
| Walkthrough: what changed, what was tested, screenshots | The proof of a task, collected from facts without a model, with what nobody proved | Taken, without a model |
| `/rewind` and Undo with files | Points to go back to before every message, edits of subagents and commands included | Taken |
| Rules with a budget, loaded by path or by need | Claude Code has rules for folders and loads skills by need. `context_parts` shows what every session starts with and how much it weighs | Was there, made visible |
| `/learn`: corrections become rules | The lead offers one short rule after a correction and writes it only after a yes | Taken |
| MCP tools loaded lazily | On by default in Claude Code | Was there |
| `/compact` keeps decisions, paths, live agents | Claude Code writes the summary, Usta adds the facts it knows for certain | Taken |
| Browser agent on a fast model | `qa` on Haiku with Usta's tools | Was there |
| Fallback of the executor to another model | `--fallback-model`: Opus to Sonnet, Fable to Opus, Sonnet to Haiku | Taken |
| Sandbox, permission rules, `/goal`, schedules, workflows | Claude Code has them; Usta builds none of its own | Was there |
| Cloud agents, its own sign-in, quotas | Usta runs the person's own Claude Code | Not taken |

## Measurements

(filled in as the rounds go)
