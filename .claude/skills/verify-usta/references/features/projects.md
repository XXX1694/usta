# Projects

A project is a folder. Usta finds its stack, connects it with Claude Code and keeps its settings on one page.

## Sub-features

- `project-add`: adds a folder and knows its stack and logo.
- `project-order`: moves it up or down.
- `project-remove`: says before the removal what becomes of its `.claude/settings.local.json`, then takes only the lines of Usta out. In a project this version was added to, a file that stood there before Usta comes back byte for byte, a file and a folder Usta made go, and the line Usta added to `.git/info/exclude` goes. In a project an earlier version was added to, the file is written anew without Usta's lines and the line in git stays; the question says so. The line also stays while a worktree holds a settings file. A settings file that is a link is never written: the page of the project says so, a session and the queue work there, and only a `claude` typed in a terminal of that project is not heard. `Settings` > `Projects` > `Remove…` says for all projects at once what is not given back whole, and says that there is nothing to take out when that is so.
- `project-page`: tabs Run, Checks, Scenarios, Knowledge, Worktrees.
- `project-inside`: asks about a folder inside another project or one that holds everything.

## How to get to it (user POV)

- `cmd-o`, the plus over the projects, `Add project` in the palette, a folder dropped on the first screen.
- `Project settings` in the menu of a project, or a click on a quiet project.

## Driving it with the driver

One picture: `scripts/feature.sh projects`.

One picture: `scripts/feature.sh projects`.

Preconditions:

- Scene `home` for the page, `--data` and a folder for adding.

Steps:

- **Page.** `key cmd-k`, `type cart merged`, `key enter` (`scripts/shots/knowledge-plain.txt`). The page of the project opens at Knowledge.
- **Menu.** `click` the dots of a project. `Project settings`, `Change folder…`, `Move up`, `Move down`, `Remove from Usta…`.

## Gotchas

- Adding a project writes into its `.claude/settings.local.json`. Use a throwaway folder.
- The file dialog of macOS cannot be driven. Give the folder on the command line.
