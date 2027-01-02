# Worktrees

Copies of the project for agents. Usta makes them, brings the needed files along, uses them again and never removes one that holds work.

## Sub-features

- `trees-list`: who works where, how much room it takes, how many copies to keep (`Copies to keep`). `Remove unused` and the refresh are there only when there is a copy.
- `trees-open`: a click on a row opens it in its place: what its session does now, the folder, `Open the chat` and `Show in Finder`. One is open at a time.
- `trees-files`: brings files that git ignores, named in `.worktreeinclude`.
- `trees-spare`: a copy held by a session that only answered and changed nothing does not fill the pool: the next session gets one more copy, and nobody loses a folder. When the pool is full all the same, the refusal names those of them that hold nothing but their talk (no second terminal, no message in the queue, no device), and `Free` (`id:fault-main-worktree`, the same notice stands in `New session`) asks the pool once more and ends those that still hold nothing: the conversation stays, the copy goes to the next session. When none is left to free, the notice says the plain advice again and nobody is ended.
- `trees-named`: two files of one name are told apart by the task of the working copy; the full path is in the tooltip.
- `trees-again`: uses a finished one again with its caches.
- `trees-safe`: asks before one with files of its own goes.
- `trees-names`: a branch is called by the words of its task.
- `trees-merge`: merges one from the list.

## How to get to it (user POV)

- The page of a project, tab `Worktrees`. `New worktree` in `New session`.

## Driving it with the driver

One picture: `scripts/play.sh feature worktrees`.

Preconditions:

- A throwaway git project with `--data` and one session in a worktree.

Steps:

- **List.** Open the tab. `id:worktrees` names the session, the branch and the size of each.
- **Limit.** Change `id:worktrees-limit`. The next session in a full house says so.

## Gotchas

- The copies live in `~/.ade/worktrees`, with `--data` beside that file. Nothing of a run belongs into the real home.
- Only what a build makes is thrown away in silence.
- The limit counts the copies of the sessions a person starts. The queue counts its own, twelve for a project, and a task of it that ended keeps its copy until the person has looked at it; what a full queue says is in [queue](queue.md).
