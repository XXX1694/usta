## Changelog

- A new worktree gets the files git ignores that the project needs, when the project lists them in `.worktreeinclude` (the same file Claude Code reads). A worktree that is used again gets the newer ones. What you or an agent changed there is never written over.

## Progress

- 2026-12-25. **`.worktreeinclude`** (`ade-git/src/include.rs`, `include/{arrive,print}.rs`). The list has the syntax of `.gitignore` and stands in the root of the project. A file comes when it matches the list, git ignores it and nobody tracks it, in the project and on the branch of the worktree: a file the branch does not ignore would show up as a new one.
  - **Into a folder git ignores only by its name.** `.env` finds `node_modules/pkg/.env` too, and that is not what was meant. Such a file comes only when a pattern names the folder (`node_modules/`, `node_modules/pkg/.env`). Whether the folder itself is ignored says `git check-ignore` about each folder above the file. `git ls-files --directory` cannot be asked: it also names an ordinary folder whose files are all ignored.
  - **How it is written:** a clone on APFS, otherwise up to 200 MB for a worktree; beside its place first, then put there in one step that never replaces a file of somebody else. Rights are those of the project, also when they are closed later; the lock of the Finder does not come along. A link stays a link when it leads inside the project by a relative path; an absolute one would let an agent change the file of the project through it, so it stays behind and is named.
  - **What Usta brought is known by its SHA-256** in `slot-N.brought.json` (600, no contents). An untouched file is renewed when the worktree is given out again, goes when the project or the list has it no more, and does not hold the worktree from being removed. A changed one stays and holds it. A file that is already the same as in the project becomes ours, so an old key never stays behind.
  - **A secret never reaches the git of the project.** On an older commit, or a branch whose `.gitignore` does not know it, git sees a `.env` Usta brought as a new file, and what was left in a worktree used to go into a patch (`recycle.rs`, `git add -A`). Usta now takes its own untouched files away before it judges, releases or gives out a worktree. One an agent changed is private work: the worktree is not given out again. The patches themselves are closed (600).
  - **Nothing here refuses a worktree.** What did not come is in `Slot::left_out` with a reason (`LeadsOut`, `TooBig`, `Changed`, `Stands`, `Shown`, `Refused`); a list nobody can read is named too and takes nothing away. The window shows it in the piece about ports.
  - `ade_git::stays_in_the_project` names the private files that stay behind when there is no list yet.
- Build folders (`node_modules`, `target`) are cloned again into a worktree that is used again when they are gone there. Before, only a new worktree got them.
- The pool holds up to 16 worktrees of a project; a person's own setting still ends at 4 (`MOST_FOR_A_PERSON`), the rest is for the queue of the night.

## Known issues

- 20 000 listed files take about 12 s in a debug build; a list of a few keys costs nothing one sees. The pool is locked meanwhile.
- Files inside a build folder that came with the worktree are compared one by one when the list names that folder: 20 000 of them cost 7 to 10 s in a debug build, a file of 4 GiB 5 s.
- A disk without hard links (exFAT) keeps new files out, they are named as refused.
