# super/candy-wins

## Changelog

- When Claude Code says that a `/goal` is met, the chat says "Goal reached" with the time it took, and the wing opens once. A goal that ended at its own limit is no victory.

## Progress

- The verdict is a line of the transcript: `type: attachment`, `attachment.type: goal_status`, `met: true`. The evaluator is a Stop hook itself (code.claude.com/docs/en/goal), so its line may come after Usta heard the Stop: the engine reads on for a minute (`engine/goal.rs`, 0.7 s, then ever later), only while a goal is set or when it is not known whether one is.
- How a goal that ended at its own limit is marked was not seen in a live transcript. Claude Code 2.1.358 knows the difference ("Goal ended by its own stop rule"), so any field Usta does not know, other than null or false, and any older version keep it silent.
- What an earlier talk brought along is older than the session and is not told again.
- The card of an active goal goes with its verdict, whatever the verdict was. An impossible goal still leaves its card until the next `/goal clear`, `/clear` or the end of the agent: its line was not seen either.

## Design

- The order of victories in one turn: the merged PR, the goal, the checks that pass again.
