# super/candy-home

## Changelog

### Changed

- A session keeps "Ready" until its work is committed. A word of thanks after the work no longer turns the row into "Answered, no files changed".
- In a low window the morning is shorter: the sentence takes one line, tasks that were checked, stopped or skipped fold into "3 more", and the question with its answers fits below. A commit with a private file says so in the row at every width.
- The status bar speaks of checks once: while a PR has checks of its own, the PR tells them. "Not checked" no longer stands beside "tests passed".
- The usage in the status bar is named: "Limit: 5h 41% · week 18%".
- Steps of a working session have a number beside their lines, and a session that has just begun says "now".
- "Review" on Home stands at the edge of the row, where "Answer" stands.
- A permission under the score of a team stands right below the last agent, not at the bottom of the window.

## Progress

- `Around::holds_its_work`: the copy has uncommitted files and they are of this session, by its own worktree or by its own edits. A folder shared with others is not guessed.
- `Pr::tells_checks` decides who speaks in the bar. A local failure stays when the PR has not failed: a fall is never hidden.
- `Rung::can_be_folded`, `Columns::is_low`: below 720 pt of height.

## Design

- One cell of the bar about checks. The limit has a short form, "Limit 41%", the fuller of the two.
- Home below 720 pt: the night folds what brings no news, never what failed, was not checked or holds a private file.
- The place of a button in a row of Home is its right edge, 76 pt wide where a section has ended work.
