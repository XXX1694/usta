# super/candy-changes, over the train of 0.8.0

## Changelog

- The sheet of a PR says the news in its heading: "Check test failed", "maria asks for changes", "Checks passed". The line over the button is gone, and the button that asks Claude to fix is the main one.
- Where nothing was committed, Changes says "Nothing to commit yet" and keeps Push in the dots.
- While the agent works, the foot of Changes is one line. In a low window the list shows four files and how many are left, so the code gets the room.
- "Give to Claude" became "Ask Claude to fix".
- When Claude Code says that a `/goal` is met, the chat says "Goal reached" with the time it took, and the wing opens once. A goal that ended at its own limit is no victory.

## Progress

- The words under the heading of the sheet of a PR dropped by 6 pt when it became Merged, because that heading is larger. It has one height now (`road::HEADING_OF_A_PR`).
- The scene `road` (`--demo road`, for the camera only) told of a lost project folder where the tree of commits stands. It tells the made-up tree now, and the merge lands in it.
- "0 commits made" came from the base branch without a pair on the server: nobody knows how much of it is new. Unless the session committed something, there is no road and Push is quiet (`Foot::when_nothing_was_done`).
- The digits of a figure that stand moved by a part of a point when the others began and ended their turn: the turn was drawn from the rounded right edge. It is drawn from the left one now.
- The verdict of a goal is a line of the transcript: `type: attachment`, `attachment.type: goal_status`, `met: true`. The evaluator is a Stop hook itself (code.claude.com/docs/en/goal), so its line may come after Usta heard the Stop: the engine reads on for a minute (`engine/goal.rs`, 0.7 s, then ever later), only while a goal is set or when it is not known whether one is.
- How a goal that ended at its own limit is marked was not seen in a live transcript. Claude Code 2.1.358 knows the difference ("Goal ended by its own stop rule"), so any field Usta does not know, other than null or false, and any older version keep it silent.
- What an earlier talk brought along is older than the session and is not told again.
- The card of an active goal goes with its verdict, whatever the verdict was. An impossible goal still leaves its card until the next `/goal clear`, `/clear` or the end of the agent: its line was not seen either.

## Design

- The heading of the sheet is the news of the PR (`sheet/news.rs`) for a failure, asked changes, a conflict, running checks and passed ones; its number goes into the line of facts. For every other state the heading names the PR and the foot keeps its line.
- Turquoise in the sheet is the step that asks Claude to fix, as it is the one main thing to do there.
- A window lower than 720 (`road::LOW_WINDOW`) lists the first four files and "4 more".
- The order of victories in one turn: the merged PR, the goal, the checks that pass again.
- Russian: a PR is «влит», not «слит».
