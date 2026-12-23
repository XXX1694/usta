# How a task of the bench is laid out

```
tasks/<id>/
  task.toml    what the agent is asked and how the result is judged
  repo/        the repository the agent starts from (committed as one commit, "start")
  setup/       optional: setup.sh, run once inside the repository before that commit; the agent never sees this folder
  check/       check.sh and hidden files; the agent never sees this folder
  solution/    files laid over repo/ that solve the task, and reply.txt, the last message of an agent that solved it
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
- No network, no packages to install: Rust without dependencies, Python 3.9 with the standard library (`python3 -m unittest`), TypeScript run by Node 22 or newer without a build step (`node --test`).
