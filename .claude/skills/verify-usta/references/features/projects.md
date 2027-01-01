# Projects

A project is a folder. Usta finds its stack, connects it with Claude Code and keeps its settings on one page.

## Sub-features

- `project-add`: adds a folder and knows its stack and logo. One folder is one project, however its path is written.
- `project-order`: moves it up or down.
- `project-remove`: says before the removal what becomes of its `.claude/settings.local.json`, then takes only the lines of Usta out. In a project this version was added to, a file that stood there before Usta comes back byte for byte, a file and a folder Usta made go, and the line Usta added to `.git/info/exclude` goes. A file the person changed meanwhile, or one an earlier version of Usta was added to, loses Usta's lines and keeps every other letter; only a file whose lines cannot be cut out safely is written anew, and the question says so. In a project an earlier version was added to, Usta has no note of who wrote the line in git: it stays, the question says so and offers `With that line` beside its answer, which takes the line too. While a worktree needs the line there is nothing to choose, and it stays. Usta leaves every worktree of the project in the same step, whoever made it, and the question counts their files. A folder is a worktree of the project only when its `.git` file and the note git keeps of it point at each other: a folder git still lists that is another project by now is named in the question and left alone, and a worktree that is a project of its own in Usta leaves with that project, not with this one. A worktree somebody moved by hand is found beside its old place or beside the project, by the note its `.git` file names; one moved further away is not. The worktrees of a bare repository, of a folder around one and of a submodule leave with it as well. Where the git folder of a project lies elsewhere and nothing proves whose it is, the question says that Usta does not know its worktrees. After that the line stays only while a worktree still holds a settings file, one of the person or one Usta cannot read. A worktree that cannot be changed is named in a notice, the project itself is left all the same and the line stays for that worktree. When Usta writes its file into a worktree, the line that hides it from git comes with it and goes with the next leave. A settings file that is a link is never written: the page of the project says so, a session and the queue work there, and only a `claude` typed in a terminal of that project is not heard. While the file behind the link holds Usta's lines of today, nothing is said, because that `claude` is heard too. A settings file that may only be read is treated the same way as long as no line of Usta stands in it: Usta never begins to write into it, and the page and the menu of the project say so. Lines Usta wrote before the file was closed are kept true and taken out, with the rights of the file unchanged. A mistake in the file behind the link is told like a mistake in any settings file, and a task of the queue that cannot begin there says what to do. A link replaced by a file is noticed within seconds. `Settings` > `Projects` > `Remove…` says for all projects at once what is not given back whole, how many files of worktrees go when they held only Usta's lines and how many lose the lines of Usta, how many empty `.claude` folders Usta made go, which files cannot be read and stay, and where its line leaves `.git/info/exclude`, in how many projects the earlier states of files stay in `.git/usta`, and how many open sessions go on and stay heard; a project and its worktree that is a project too are asked about once. When there is nothing to take out it says so and does nothing. It is offered as long as a leave would change a file, also when only the line in git is left of Usta, and looks again each time Settings open. Usta writes nothing into a project when it cannot keep aside what stands there, and names the data folder in that refusal; if the hooks are already in place it does not say that it cannot hear Claude. A settings file that held only Usta's lines is deleted only when the record says Usta made it: without a record the empty file stays. When the host cannot install into a worktree it still hides the settings file from git and notes the line, so a later leave can take it. What it kept of a folder is deleted at a start once thirty days have passed since the start that first missed the folder; a start that finds the folder begins the count anew, and a folder on a disk that is away or behind a door Usta may not open is not missed. One leave runs at a time, also beside the host. It waits for the other one ten seconds at most: after that it changes nothing, the lines stay, and a notice says that Usta is already changing this repository elsewhere.
- `project-page`: tabs Run, Checks, Scenarios, Knowledge, Worktrees.
- `project-inside`: asks about a folder inside another project or one that holds everything.

## How to get to it (user POV)

- `cmd-o`, the plus over the projects, `Add project` in the palette, a folder dropped on the first screen.
- `Project settings` in the menu of a project, or a click on a quiet project.

## Driving it with the driver

One picture: `scripts/play.sh feature projects`.

One picture: `scripts/play.sh feature projects`.

Preconditions:

- Scene `home` for the page, `--data` and a folder for adding.

Steps:

- **Page.** `key cmd-k`, `type cart merged`, `key enter` (`scripts/shots/knowledge-plain.txt`). The page of the project opens at Knowledge.
- **Menu.** `click` the dots of a project. `Project settings`, `Change folder…`, `Move up`, `Move down`, `Remove from Usta…`.

## Gotchas

- Adding a project writes into its `.claude/settings.local.json`. Use a throwaway folder.
- The file dialog of macOS cannot be driven. Give the folder on the command line.
