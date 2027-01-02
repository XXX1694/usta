## Changelog

- The result of a merge begins with a whole line in every window; a half line stood at its top.
- At a conflict inside the file, a long line that a choice drops is told from where the two sides differ.
- A pull request counts comments that are not resolved; a comment with an answer was called one without.
- Several unsaved files are counted as files, not as reasons.
- "1 more reason" no longer counts the offer to show mistakes in the code.
- A conflict names the branch as the place of the change: "The same lines are changed in round-prices".
- The number of files and lines of a pull request is never cut; the line breaks instead.
- Files says that the project folder is gone in the same words as Commits, with "Find the folder…", and offers no new file there.
- The dot of a pull request that Claude is fixing is turquoise.
- "Abort the merge" stands beside the name of the merge, so "Finish the merge" keeps its neighbour in a narrow editor.
- The checks that passed stand under their heading, one step in.

## Progress

- `editor/document/bringing.rs::whole_lines` is the one place that settles where a jump in the editor stops.
- `editor/reasons.rs::Who` tells an agent from a branch: a branch never does anything in a sentence.

## Design

- A jump in the editor ends on a whole first line.
- A branch is a place ("changed in main"), never somebody who changed something.
- An offer is not counted among the reasons.
- `PrSign::Mends`: an agent fixes the pull request, the dot is `accent.mark`. `Goes` stays quiet: the server works, not an agent.
