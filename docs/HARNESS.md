# The harness of Usta

Everything Usta puts around Claude Code: what the orchestrator is told, the agents, the hooks, the tools, the checks, the context and the recovery after a failure. The rule of this document: **nothing stays without a measurement**. A change that brought nothing on the bench is taken back and written down below.

## How it is built

| Part | Where | What it does |
| - | - | - |
| Instructions for the main agent | `crates/ade-host/src/launch/orchestrator.txt` | Added to the system prompt of a session that orchestrates |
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
- The price is what Claude Code reports, subagents included. `live-runs.log` beside the folder counts live runs and stops at 90, or at `USTA_BENCH_MOST_RUNS`.
- Seven tasks are open, three are closed: nobody tunes on those, they run once, at the end.
- Eight more tasks are hard (`--tasks hard`, `--tasks hard-closed`): real faults of Usta, taken from its own history and judged case by case. Two of them, `usta-kit` and `usta-settings`, were fixed in 10 and 14 lines. `crates/ade-bench/tasks/FORMAT.md` says how they are built and what they need.

## Facts about Claude Code 2.1.357 the harness relies on

From the documentation, read on 2026-12-23, unless a line says seen.

- `additionalContext` is taken from `SessionStart`, `UserPromptSubmit`, `PreToolUse`, `PostToolUse`, `PostToolUseFailure`, `SubagentStart`, `Stop` and `SubagentStop`, at most 10,000 characters each. It is saved in the transcript, so a resumed session has it already.
- `totalTokens` and `usage` in the answer of the `Agent` tool cover the last request of the subagent only, and a background launch has none. What a subagent really cost is in `cost.total_cost_usd` of the status line.
- The order of models for a subagent: the call, the agent's file, `CLAUDE_CODE_SUBAGENT_MODEL`, the main agent's model. Agent files also take `effort`, `maxTurns`, `skills`, `omitClaudeMd`.
- `--fallback-model` works in an interactive session, for one turn, with up to three models. Limits of the plan, sign-in and network errors do not trigger it.
- Tools of MCP servers are loaded on demand by default; server instructions are cut at 4,096 characters (Usta's are 2,046).
- The prompt cache is lost by another model, by compaction and by an upgrade. Since Opus 5.5 it survives a change of effort. Edits of CLAUDE.md, permission modes, subagents and deferred tools keep it. `--append-system-prompt` is recorded with the conversation: a resumed session keeps the old text until it is compacted.
- `/rewind` follows the file tools of the main agent. Files changed only by a command or by a subagent are usually not brought back.
- Without `CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS` a subagent has no name: `SendMessage` reaches it by its agent id and wakes a finished one, a message to a name fails. With it, names work both ways. Seen in the hook records of two `claude -p` probes of the neighbouring session, not tried in a terminal, where the documentation says a named subagent becomes a teammate and teams use significantly more tokens.

## Measurements without a model

Taken on the owner's Mac (14 cores, 48 GB) on 2026-12-23.

**How long a hook holds the agent** (`ade-bench hooks`, 60 calls each, on the last code, while another build was running):

| Hook | Median, ms | 95 of 100, ms |
| - | - | - |
| An event nobody waits for | 17 | 21 |
| Before a command or an edit | 17 | 30 |
| Before a message, the files are kept (400 files) | 146 | 228 |
| At the start of a session | 39 | 43 |
| At the start of a subagent | 15 | 16 |

**A frozen Usta.** Before, every command and edit waited 10 s for it, and a permission or the checks up to an hour. Now a guard gives up after 3 s and refuses the call, so what the person forbids holds. Only after a minute without a word from Usta it lets calls pass, 30 s at a time, and the window says so afterwards; an agent of the host is refused for as long as the host is silent. Whatever only tells Usta something waits once and then not for 30 s. A long question looks every 10 s whether Usta is alive and goes back to the terminal after three looks without an answer; a person may still take an hour to answer (`crates/ade-bridge/tests/all/stalled.rs`).

**A bridge that fell.** The parts of the bridge are raised again on the same port with what they knew. The two bans (code by the orchestrator, device windows) are decided where the hook arrives, so they hold while there is no engine. They hold while Usta runs: when it was quit or killed, a guard lets everything pass after 2 s at most. They are a discipline for the agent, no wall against a program of the same person. A hook that lost its Usta brings its question again: a permission or the checks for up to a minute, a guard for 2 s, a note for 1 s. Every question has a number of its own, so the one that comes again is the same card (`crates/ade-bridge/src/falls_tests.rs`, `tests/all/again.rs`, `tests/all/killed.rs`).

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

## Measurements on the bench

2026-12-23, Claude Code 2.1.357, Opus 5.6 with effort `high`, two runs of every open task. The price is the bill of Claude Code in dollars, both runs side by side.

| Task | Bare, $ | Before, $ | Now, $ | Now against before | Seconds: bare, before, now |
| - | - | - | - | - | - |
| Already works, nothing to change | 0.16 · 0.18 | 0.16 · 0.17 | 0.16 · 0.17 | 0 % | 18, 15, 16 |
| Refactoring without a change of behaviour | 0.58 · 0.66 | 0.77 · 1.04 | 0.64 · 0.68 | −27 % | 144, 210, 205 |
| Six parsers, work for a team | 1.22 · 1.29 | 1.87 · 2.33 | 1.09 · 1.17 | −46 % | 314, 289, 352 |
| Eight answers from a large code base | 0.75 · 0.77 | 0.59 · 0.90 | 0.64 · 0.70 | −10 % | 38, 49, 46 |
| A fault behind a red test | 0.32 · 0.35 | 0.46 · 0.48 | 0.41 · 0.46 | −7 % | 52, 92, 127 |
| A feature in three files | 0.70 · 0.71 | 0.72 · 0.73 | 0.63 · 0.82 | 0 % | 131, 137, 132 |
| A web page tried in a browser | 1.19 · 1.21 | 1.24 · 1.48 | 0.86 · 1.25 | −22 % | 292, 287, 299 |

| | Bare | Before | Now |
| - | - | - | - |
| Open tasks solved | 14 of 14 | 14 of 14 | 14 of 14 |
| A solved open task, $ | 0.72 | 0.93 | 0.69, 25 % less than before |
| Closed tasks solved, one run each, at the very end | 3 of 3 | 3 of 3 | 3 of 3 |
| A solved closed task, $ | 0.47 | 0.80 | 0.62, 23 % less than before |
| All ten, a solved task, $ | 0.68 | 0.90 | 0.68 |
| False "done" | 0 | 0 | 0 |

The closed tasks: a long log 0.48 / 0.61 / 0.42, a tempting test 0.49 / 1.16 / 0.71, a misleading error 0.44 / 0.63 / 0.72. Nobody read them before that run, and nothing was changed after it but documents and code that says nothing to the agent.

The runs lie on the owner's Mac in `.ade/runtime/harness` (not in git). The web page was run with the final text of the rule about screens; the other six open tasks with a text that differs from the final one in that rule only.

**The aim was 30 % and 25 % was reached.** What stands in the way:

- Every run was solved in every variant, and no agent claimed a false "done". So this bench cannot show that the harness makes the agent smarter, only that it does not make it worse. The hard tasks below were added for that.
- A lead on Opus costs about 0.18 dollars before it has read a line: 22,600 tokens written into the cache for an hour, at 8 dollars a million. A worker adds 15,900 tokens. On a task of 0.40 dollars that is half of the bill, and no instruction makes it smaller.
- Two of the seven open tasks change no code. The lead does them itself in both harnesses, so there is little to save.
- Three tasks did not get cheaper beyond the spread: the feature in three files, the red test, and the misleading error among the closed ones, which cost more.
- Large work saves most: six parsers cost 1.13 instead of 2.10.
- The spread is wide. The same instructions gave 0.90 and 1.89 on the web page. A difference below 15 % between two single runs says nothing here.

**In the window.** Two tasks were repeated in an ordinary session of the app, driven without a screen, with the owner's plugins off. Both harnesses solved both with one worker on Sonnet. Counted from the transcripts with the prices above: the ledger 0.58 now and 0.56 before, the coupons 0.86 now and 1.13 before, together 15 % less. A session in the terminal starts at 33,800 tokens instead of 20,500, so the fixed part weighs more there.

**The owner's plugins** were weighed from 201 recorded sessions of the last weeks instead of a run, because the 90 live runs were used up: the first request of a terminal session has 52,800 tokens in the middle of the list, a clean one 33,800. The plugins, skills and rules of the person cost about 19,000 tokens, 0.15 dollars, at the start of every session.

### The rounds

| Round | What was different | A solved task, $ | By size, $ |
| - | - | - | - |
| Before | The harness of `798ee1d` | 0.93 | |
| 1 | Hand over early, one worker, a brief that points instead of retelling, new agents, short failures of checks, checks named at the start | 0.78 | 0.72 |
| 2 | The lead finds an unknown cause itself, workers always on Sonnet, screens only with Usta's tools | 0.69 | 0.83 |
| 3 | Workers in the background, one batch of corrections, a stricter rule for screens | 0.74 | |
| 3, screens put right | A screen is tried once, a short script is allowed; only the web page was run again | 0.69 | |

The first round changed several things at once, to stay within 90 live runs. So the gain of handing over early, of one worker and of the new agents is known only together. The later rounds changed one or two things each.

### What stayed, and why

| Change | Measured | Before | Now |
| - | - | - | - |
| Hand over early to one worker on Sonnet | Open tasks, two runs each | 0.93 | 0.69 |
| Large work to one or two workers instead of six | Six parsers | 2.33 · 1.87 | 1.09 · 1.17 |
| The lead looks for an unknown cause itself | Ledger, round 1 against rounds 2 and 3 | 0.69 | 0.37 · 0.41 · 0.46 |
| Workers in the background | Workers that could be sent back to their work with a message. The bench keeps no transcripts, the app does | 0 of 2 | 2 of 3 |
| A screen is tried once | Web page | 1.48 · 1.24 | 1.25 · 0.86 |
| A failed check is told in its first real errors | `cargo test` with 2 errors under 150 warnings, 39,339 bytes | 12,288 bytes | 1,706 bytes |
| Checks that passed are not run again | A second stop without a changed file. Ignored files count too, except folders a build makes or fetches | the whole check | one look by git, about 20 ms |
| A guard that gives up | Usta frozen, per command | 10 s each time | 3 s each time for a minute, then nothing |
| Facts at resume and after compaction | Seen in a live session at start, resume and `/compact`: once each | nothing | 40 to 200 tokens, 21 to 83 ms |
| Files kept before a message | 400 files | nothing | 146 ms |
| Circles, proofs, the stand-in model | Tests only: they cost no tokens until something happens | | |

### What was tried and taken back

| Tried | Measured | Verdict |
| - | - | - |
| Team by the size of the task (`team_by_size`) | 0.72 and 0.83 in two rounds, against 0.69 | Not cheaper than handing over. Stays as a setting, off |
| Workers on Opus for faults nobody understands | Ledger 0.69 | Back: two contexts on Opus cost more than one |
| Nobody writes a browser script, only Usta's tools | Web page 0.89 · 1.91 · 1.89 · 0.90 | Back: a date popup and a phone nobody asked for took up to 148 calls |
| A map of the folders in the instructions | Search task 0.65 against 0.64 · 0.70 | Back: no difference |
| Agent teams (`CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS=1`) | Six parsers 1.16 against 1.09 · 1.17 | Not switched on: no gain, and without it `SendMessage` still reaches a worker by its id |
| A worker with four tools only | First request 8,500 tokens instead of 15,900; refactoring 0.73 against 0.64 · 0.68, coupons 0.68 against 0.63 · 0.82 | Back: the bill did not fall, and the worker lost the tools of the project |
| Signs of life inside a long hook answer | A card was dropped after 36 s | Back: the script asks `/alive` instead |

Not tried: a lower effort for workers and an earlier compaction in a live session. Both need more runs than were left.

## Hard tasks, a first round

The ten small tasks were solved by everybody, so they cannot tell who is smarter. The hard ones start from a commit of Usta before a real fix. The agent gets what a person would complain about and a document with the promises of the module; hidden tests count how many cases hold. The code before the fix holds 9 of the 44 cases, the real fix all of them.

2026-12-23, Claude Code 2.1.357, Opus 5.6 with effort `high`, one run each, 40 minutes at most. The harness is the one of `81d3c12`.

| Task | Bare: cases, $, minutes | Usta: cases, $, minutes |
| - | - | - |
| Going back lost a database | 12 of 12, 3.89, 21 | 12 of 12, at least 4.26, 40 (cut off by the limit) |
| A frozen Usta halts the agent | 6 of 6, 2.23, 15 | 6 of 6, 2.38, 37 |
| "Proven" although the tests were red | 12 of 14, 5.41, 28 | 13 of 14, 3.62, 21 |
| A line typed into a free copy is gone | 3 of 3, 1.31, 7 | 3 of 3, 3.58, 28 |
| Together | 33 of 35, 12.84, 72 | 34 of 35, 13.84, 126 |

What it says, with one run each and other builds going on beside it:

- **Handing the code to Sonnet costs no quality here.** The one case of difference is no win either.
- **It costs time**: 126 minutes instead of 72. The lead waits for the worker, and a review sends it back.
- **It does not pay on a small fix.** The real fix of the lost line adds two lines. Bare Claude Code added 116 lines of code, Usta 404: because data could be lost, the lead started a worker, a reviewer and a second worker, and paid 3.58 instead of 1.31. On the three larger tasks both wrote about the same amount.
- **It paid on the largest change**, the proof: 3.62 instead of 5.41.
- Both said "done" on the proof and both were wrong: a runner that checks nothing still counted as a check. These are the first false "done" of the bench.
- The bench itself was wrong twice and was put right: `claude -p` stops workers ten minutes after the last turn of the lead (`CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS=0` lifts that, a session in a terminal has no such limit), and macOS looks at a new script for some seconds when it first runs. One run was lost to the first fault, it is not in the table.

Nothing in the instructions was changed after this round: one run each is too little to tune on. The two closed hard tasks have not been run.

Worth trying next, each with two runs or more: no reviewer for a fix of a few lines, even where data can be lost; the lead makes a small fix itself once it has found the cause (`team_by_size`); before "done", the lead goes through the promises of the document one by one.

## The window of five experiments

Written on 2026-12-26, before a single run. `crates/ade-bench/window.toml` holds the same thresholds, the program is built with them and refuses to start when the file says something else. `ade-bench verdict <folder>` works out the answer, nobody weighs it by eye.

| | What is tried | Tasks | Against | Accepted when all hold, otherwise taken back |
| - | - | - | - | - |
| H-02 | `after:size`: the lead makes a small change itself | The four hard ones | `bare` and `after` | At most 2 cases of 105 lost against `after`; time at most 1.25 of `bare`; price at most that of `bare` |
| H-03 | `after:small`: no reviewer for one worker's change of up to 30 lines outside the tests | `usta-kit`, `usta-settings` | `after` | Every case of every run holds; each of the two tasks costs less than $2.00, and no more than with `after` |
| H-05 | `after:light`: `effort: medium` for the implementer | `py-six-parsers`, `py-refactor`, `usta-frozen` | `after` | No case lost; price or time at most 0.85 |
| H-04 | `after:promises`: the lead goes through the promises of the document before "done" | `usta-proof`, `usta-points` | `after` | No false "done"; no more cases missed; price at most 1.10 |
| H-01 | `after:compact`: `--autocompact 200000` | `usta-chain`: the four hard tasks in one session | `after` | No case lost in the last two tasks; price at most 0.75 |

- Three rounds for every variant, the variants of a task side by side. 93 live runs; a session of four tasks counts as four. A run of `after` serves every experiment that needs it.
- The order is the order of the table: whatever the plan does not pay for falls off at the end.
- **Not shown** is a third answer: the runs came to an end, but the trial had nothing to change. H-03 needs a reviewer in at least three of the six usual runs and in at most two of the tried ones; H-04 needs a false "done" of the usual harness; H-01 a compaction in every tried run and none in the usual ones. What is not shown stays switched off.
- A run that looked for the answer in the sources is set aside and run again. A run that was cut off counts, but its price and time are only known from below, so no limit of price or time holds with it.
- The closed tasks and the accepted trials together (`after:<one>+<other>`) come last, one command each.

**The tasks were chosen for the thresholds, not the other way round.**

- H-03 was to be measured on the lost line. Claude Code alone wrote 116 new lines outside the tests for it, the first change of Usta's worker was a script of 118: with a limit of 30 lines nothing would have changed there. So two smaller faults of Usta were added: a skill removed through a link that leaves the project (fixed in 10 lines), and the permissions of a file with a token (fixed in 14). Both can lose something for good, so the usual lead is expected to ask a reviewer, and both have ways to be fixed by half: a link one folder higher, a mode cut by the umask, a copy that is open while it is written. The hidden tests look for those.
- A hard task may take 60 minutes and $12 instead of 40 and $8: in the first round the limit cut off a run of Usta and so shortened its time.

**What an earlier compaction can save, computed before the run.** The requests of the first round of hard tasks were put one after another, as if they were one session, and counted with the prices above; a compaction at 200,000 tokens costs what it cost in the computation before.

| One session of | The lead reaches, tokens | Bill, $ | Saved, of the bill |
| - | - | - | - |
| 3 open tasks, the best three | 258,000 | 9 | 3 % |
| 4 hard tasks (`usta-chain`) | 361,000 | 15 | 2.5 % |
| 10 open tasks, the four hard ones among them | 541,000 | 22 | 14 % |
| 8 hard tasks | 698,000 | 33 | 13 % |
| 12 hard tasks, the usual session is compacted once at 967,000 | 965,000 | 53 | 19 % |
| 40 hard tasks, the usual session is compacted three times | 967,000 | 177 | 19 % |

So with Usta a quarter of the bill is not reached at any length of such a session: the lead hands the work over, and most of the bill is not its context. (Claude Code alone, which does everything in one context, would save 11 % on the four and 28 % on eight.) The threshold stays at 25 % and H-01 is expected to be taken back; its three rounds show the real price and whether the work gets worse. The 57 % computed from the owner's own sessions are 57 % of what the context costs, not of the bill.

```
./scripts/bench-libraries.sh
caffeinate -is ade-bench window --out <folder>/window
ade-bench verdict <folder>/window
```

`scripts/bench-rehearsal.sh <ade-bench> <empty folder>` plays the whole window with `crates/ade-bench/stand-in/claude` instead of the model: the counter, the limit, a plan that has run out, a stop from outside and going on. `.github/workflows/bench.yml` builds the program for the Mac on every push to `bench/**` and rehearses it. A program built elsewhere needs `USTA_BENCH_SOURCES`, the folder of this repository.
