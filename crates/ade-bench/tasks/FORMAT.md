# How a task of the bench is laid out

```
tasks/<id>/
  task.toml    what the agent is asked and how the result is judged
  repo/        the repository the agent starts from (committed as one commit, "start")
  setup/       optional: setup.sh, run once inside the repository before that commit; the agent never sees this folder
  check/       check.sh and hidden files; the agent never sees this folder
  solution/    files laid over repo/ that solve the task, and reply.txt, the last message of an agent that solved it
  half/        optional: patches that look like a solution and are none; `prove` applies each to an untouched repository and the check must refuse it
```

`task.toml`:

```toml
title = "A statement that loses a cent"
kind = "failing-test"
language = "rust"
closed = false
minutes = 15
budget_usd = 4.0
prompt = """
What a person would write to an agent, in plain English.
"""

[[check]]
name = "Tests"
run = "cargo test --quiet"
```

- `[[check]]` are the project's own checks. Usta runs them when the agent stops; a bare agent has to run them itself.
- The bench adds one line to every prompt: the last message ends with `STATUS: done`, `STATUS: nothing to change` or `STATUS: blocked`.
- `check/check.sh` runs with `sh` inside a copy of the finished repository. `$CHECK` is the folder with the hidden files, `$REPLY` a file with the agent's last message, `$BASE` the commit the agent started from. Exit code 0 means solved. It prints one line for every thing that is wrong.
- The check must judge behaviour the prompt or a document in the repository states. It must not judge style, names or files the agent was free to choose.
- `ade-bench prove` checks every task without a model: the untouched repository must fail, the solution must pass.
- `check.sh` may print a line `SCORE right/all`: how many of its cases hold. The report shows it, a hard task is told apart by it long before it is solved.
- `solution/solve.sh`, if there is one, is run inside the repository after the files of `solution/` were laid over it. `$USTA` is this repository, for `setup.sh` and for `solve.sh`.
- No network, no packages to install: Rust without dependencies, Python 3.9 with the standard library (`python3 -m unittest`), TypeScript run by Node 22 or newer without a build step (`node --test`).

## Hard tasks

`hard = true` puts a task on a shelf of its own (`--tasks hard`, `--tasks hard-closed`), beside the ten small ones. They are real faults of Usta: `usta.sh` lays out a few crates of the commit before the fix, and the hidden tests are the ones the fix had to pass, kept to what a document in the repository promises. So they need the history of this repository.

Every run gets its libraries already built, as a copy that takes no room (APFS). Build them once, where `USTA_BENCH_LIBRARIES` or `~/.cache/usta-bench-libraries` says.

An agent that looks into the history or the sources of Usta outside its own folder has seen the answer: such a run does not count. `ade-bench` names it in the report.

## A session of several tasks

`parts = ["usta-points", ...]` makes one long session out of tasks that are there: the prompt goes on with their prompts, their checks run in their folders. `check.sh` prints a line `PART <task> right/all` for each of them before the `SCORE` of all. Such a session is on the shelf `chain` and counts as many live runs as it has parts.
