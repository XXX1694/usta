## Changelog

- A variant whose agent had left its branch, or had stopped halfway through a rebase or a bisect, comes back with every edit when you take it.
- Edits that a rebase or a merge had put aside, and commits a bisect began from, are never left behind when the copy of a variant leaves.
- The comparison of variants always shows what each agent said at the end, also when it changed nothing.

## Progress

- 2026-12-26. A copy without a branch comes back on a new `task/kept` from the commit it stood on, or from the base of its group when that commit is gone: the keepsake holds every file either way. What only a copy knows is wider than its HEAD: `retire::BEGAN_FROM` names the files git keeps for a rebase, a merge and a bisect, and a commit in them that no branch, tag or remote holds keeps the copy as loose commits do. "Remove..." gives each of them a branch with `git branch`, because `git switch` refuses halfway through a rebase.
- The words of a variant are the last message of its main agent, heard by the host from the bus (`Variants::hears`), not the sentence in the proof of its turn. The bridge writes a proof only for a turn that changed, checked or saw something, so an agent that only answered had no words at all.
