# Agents and skills

The helpers of a project and what they know: taken from a library, written by hand or made out of prompts.

## Sub-features

- `kit-library`: planner, implementer, reviewer and qa from the library.
- `kit-edit`: changes instructions, description and model.
- `kit-import`: makes skills out of a folder of prompts.
- `kit-remove`: deletes one, its file or folder in `.claude` with it (`Delete agent`, `Delete skill`). What is removed goes to the Trash, and the question says so; a linked skill folder loses the link alone.

## How to get to it (user POV)

- The page of a project, tab `Knowledge`, sections `Agents` and `Skills`. Each unfolded section offers its own: `New agent` or `New skill`, `Add from library` of that kind; `Import prompts…` stands under `Skills` alone.

## Driving it with the driver

One picture: `scripts/play.sh feature agents-and-skills`.

Preconditions:

- A throwaway project with `--data`: this writes into `.claude/agents` and `.claude/skills`.

Steps:

- **Edit.** Open an agent of the list. `id:kit-model` and `id:kit-body` hold its model and its words, `id:kit-save` writes the file.

## Gotchas

- The import begins with a file dialog that cannot be driven.
- A copy that was edited stays as it is when the library changes.
