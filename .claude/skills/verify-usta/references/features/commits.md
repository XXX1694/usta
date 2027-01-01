# Commits

The history of the project is a tab of the right island: my branch, the branches of the agents, what is on the server and what is only here.

## Sub-features

- `commits-tree`: the tree of the open project in the tab `Commits`, under a head with the name of the project. It stands beside a session, beside Home and beside the page of a project.
- `commits-open`: a click opens a commit with its files.
- `commits-server`: says in words what waits to be pushed or fetched.
- `commits-agents`: the branches of agents grow beside it and lead to their sessions.
- `commits-branch`: makes a branch or a session from a commit.

## How to get to it (user POV)

- The tab `Commits` of the right island, `View` > `Commits`, `Commits` in the palette, `Commits` at the foot of the list of projects, the branch cell of the bar. The same command puts the island away when the tree is in it.
- The menu of a commit: `New branch here…`, `New session from here…`, `Open on GitHub`, copy the hash.

## Driving it with the driver

One picture: `scripts/play.sh feature commits`.

Preconditions:

- Scene `home` or `chat`: every project of the demo has a history.

Steps:

- **Open.** `key cmd-k`, `type commits`, `key enter` bring the tab with the keyboard in the tree; then `key down`, `key enter`. The page `id:commit-page` names the files.
- **Leave.** `key escape`. The tree has the keyboard.

## Gotchas

- A commit is read in the middle, in place of the chat, until it is closed; the tree stays beside it.
- Without a session (Home, the page of a project) the right island stands only for `Commits` and `Files` and offers these two tabs alone; `cmd-j` puts it away.
- In a partial clone a file whose content was never downloaded says `Its content in git is not downloaded to this Mac`; the other files of the commit are shown.
- A commit written in another encoding (`encoding windows-1251`) is read by its header.
