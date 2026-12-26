## Changelog

### Changed

- Comparing variants: the checks and the size of the change stand first, so they are in sight in a small window too. Only a variant whose checks did not fail has a filled button.
- When it broke: the track says where it passed and where it broke, a click on a place leads to its message, and the message that broke the check has a red line.
- A rule that Usta offers begins with the rule itself, and after Save one sees what was saved.
- Another agent than Claude is named under the title of its chat, and the limit at the bottom says that it is Claude's.
- An empty side panel folds away in a large window too and comes with the first change.
- In a narrow chat the hour of a message stands over it, under the pointer only.
- Kazakh: a file that is read or written keeps its name whole, and the tab of the agents is called Агенттер.

## Progress

- `scripts/shots.sh` gives every picture a temporary folder of its own: a rule saved in one picture stood as saved in all that followed.
- `Cockpit::message_of_a_point` finds the message of a restore point by the time, as `point_before` finds the point of a message.
- A kept rule is told in the words of its file (`rules/look.rs`), because the person may have edited what the agent offered.
- While git is read for the first time, the panel stays when the session is known to have changed files, so it does not slide in at every opening.

## Design

- The order of a comparison is one at every width: head, checks, change, what the agent says, picture, time, cost, questions. In a narrow window a row that says itself has no name above it. "Touched checks" is no row, it is a second line under the checks.
- `Take this` is `offered` unless a check fell, then it is a `word`.
- Under the track of a finding stand two words in `type_note`: the first ends at the last green place, the second begins at the first red one. How many runs agree is in the tooltip of the headline.
- The rule beside a message is `state.failed` while the finding that names this message, and no other, is in sight.
- An offered rule is `type_living`, under it one line of `type_meta`; the words of the person are in its tooltip. Its button says Save the rule, because no title does.
- The signs of a message stand in one place, left of it: change, go back, make a rule. Where they do not fit beside the hour they take its place. In a narrow lane there is room for two, then the rule is in the menu of the message.
- Under the title of a chat another agent stands before the worktree, because a narrow head cuts the end.
- A command that ran without asking stands in the notice with a copy sign in its block; there are no details to hide.
