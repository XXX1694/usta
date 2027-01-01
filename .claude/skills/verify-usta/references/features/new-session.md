# New session

A form that begins with the question `What should Claude do?` and starts an agent in the project folder or in a worktree of its own.

## Sub-features

- `new-task`: Enter starts with what was written, an empty field starts an empty session.
- `new-choices`: agent, model, effort, permissions and the orchestrator fold into one line.
- `new-worktree`: works in a separate copy on a branch named by the task.
- `new-setup`: runs the approved setup of the project before the task goes.
- `new-issue`: a link or a number of an issue brings its title and text along.
- `new-issue-list`: `From an issue…` lists the issues of the person.
- `new-task-link`: a link to Linear, Jira, Sentry or Figma says whether Claude can open it.
- `new-in-the-way`: says what is missing with its button, and `Start` comes alive by itself.
- `new-kept`: keeps the words when the form is closed.

## How to get to it (user POV)

- `cmd-n`, `+` after the pills of the strip, `Session` > `New Session…`, the menu of a project, the row of a project without sessions on Home, `New session from here…` on a commit.

## Driving it with the driver

One picture: `scripts/play.sh feature new-session`.

Preconditions:

- Scene `home`.

Steps:

- **Open.** Play `scripts/shots/new-session.txt`. The keyboard stands in `id:new-session-task`.
- **Choices.** `click id:new-session-choices`. Agent, model, effort and permissions unfold; `id:new-session-fewer` folds them.
- **Link.** Play `scripts/shots/task-link.txt`. Under the field stands what Claude can do with the link.

## Gotchas

- A worktree is offered only in a git project with a first commit.
- `cmd-n` twice does not stack two forms.
- In the demo `Start` starts no real agent.
