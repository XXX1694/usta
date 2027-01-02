# Checks

The own commands of a project run when an agent says that it has finished. A failure goes back to the agent, without a model in between.

## Sub-features

- `checks-suggested`: suggests checks for the stack.
- `checks-approve`: runs only what the person approved, word for word.
- `checks-back`: a failure sends the agent back with the first real errors.
- `checks-tries`: after the allowed tries it says that the checks failed.
- `checks-skip`: does not run again what passed on the same files.

## How to get to it (user POV)

- The page of a project, tab `Checks`. `id:bar-add-checks` in the bar when a project has none. Without checks the form stands under `They run when the agent finishes`.

## Driving it with the driver

One picture: `scripts/play.sh feature checks`.

Preconditions:

- Scene `home`, then the page of a project. A real run needs an agent.

Steps:

- **Page.** Open the page as in [projects](projects.md) and choose the tab `Checks`. Each check stands with its command.
- **Result.** In scene `chat`, `click id:bar-checks`. The popover names the last run.

## Gotchas

- A command that changed in `.ade/config.toml` does not run. The version that was approved goes on until a new yes.
- Nothing is checked while helpers still work.
