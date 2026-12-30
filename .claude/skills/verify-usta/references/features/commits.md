# Commits

The history of the project stands under the sessions: my branch, the branches of the agents, what is on the server and what is only here.

## Sub-features

- `commits-tree`: the tree of the open project, folded by its edge.
- `commits-open`: a click opens a commit with its files.
- `commits-server`: says in words what waits to be pushed or fetched.
- `commits-agents`: the branches of agents grow beside it and lead to their sessions.
- `commits-branch`: makes a branch or a session from a commit.

## How to get to it (user POV)

- `Commits` at the foot of the sidebar, `View` > `Commits`, the branch cell of the bar.
- The menu of a commit: `New branch here…`, `New session from here…`, `Open on GitHub`, copy the hash.

## Driving it with the driver

One picture: `scripts/feature.sh commits`.

Preconditions:

- Scene `home` or `chat`: every project of the demo has a history.

Steps:

- **Open.** `click id:commits-here`, `key down`, `key enter`. The page `id:commit-page` names the files.
- **Leave.** `key escape`. The tree has the keyboard.

## Gotchas

- In a narrow window a commit takes the middle and hides the chat until it is closed.
- In a partial clone a file whose content was never downloaded says `Its content in git is not downloaded to this Mac`; the other files of the commit are shown.
- A commit written in another encoding (`encoding windows-1251`) is read by its header.
