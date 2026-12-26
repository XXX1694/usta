## Changelog

### Changed

- Before you take a side in a conflict, one line at the buttons says what goes: how many lines and which. It stands for the open place and for "Take all", also when both branches are yours.
- In a narrow window the sides of a conflict are called as in a wide one: "On this Mac" and "On GitHub", "Mine" and "Theirs".
- "Merged" at the end of the road in Changes offers "Bring into the project", as the chat does.

### Fixed

- "Tests passed" stands at the commit of the session only. A commit you make afterwards from its panel has no word of its own, and the history does not call it the work of the agent.
- What you save by ⌘S after a file of a merge was settled goes into the merge. If marks of a conflict are back in it, the merge does not end and names the file.
- In a narrow window the bar over a conflict no longer writes its words one letter under the other, and "Finish the merge" is not cut off.

## Progress

- Which commit took the work is read from git and the proof, so it survives a restart (`newest_of_the_work` in `cockpit/commits.rs`): from the oldest to the newest, a commit counts when it takes a file of the proof that no earlier one took, when it was there before the proof ended, or when the session is known as its maker. `GitView::earlier` keeps the commits behind the one that is shown where there is no server and no base.
- A commit from the panel is written down as made by the session only when the session had something to commit (`Cockpit::has_work_to_commit`).
- `finish_merging` stages again what belongs to the merge and was written later: files that were settled and files the merge brought. Files of nobody's merge stay out.
- The losses are lines that stand on one side and nowhere on the other, empty ones left out (`editor/losing.rs`). They are weighed once per change of the text.
- Scenes `saves`, `saves-pr`, `parted` and `parted-here` lay a real git project into the temporary folder (`stage/table.rs`); `asks` ends with a question. A script may begin with `# first <name>`: that script runs first in the same folder, so the picture is taken after a restart.
- The rule of "Asks you" was held against 190 answers of our own runs: none was taken for a question by mistake. All of them are runs without a person, and none ended with a question at all.

## Design

- A bar whose buttons do not fit breaks into a second line. It never squeezes its words.
- The price of a choice stands beside the choice, in one quiet line, and names the button it belongs to: "“On GitHub” drops 2 lines" and the lines themselves. No colour, no question afterwards.
