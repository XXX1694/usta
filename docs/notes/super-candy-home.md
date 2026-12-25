# Home, the sidebar and the team, polished

## Changelog
- An answer on Home stands for a moment, then its block folds and the next question comes to its place: nothing jumps any more.
- The sentence of Home says anew only what changed.
- The sidebar is quieter than the page beside it: bright are the open session and the one that waits for you, and projects where nobody is are one line.
- The second question on Home takes two lines, and a row of who works shows its steps once.
- After a night the queue is a ladder: every task a bar on one scale from the evening to now, with the time the limit stood still, so one look tells how it went. A click unfolds the price, the time and the change.
- The team opens over the whole window as a score: who called whom, what everybody does and when. Pull its line back to see how the work went, let it go and it is now again. "Show the team" opens it from four agents on.

## Progress
- `home/held.rs` knows how the asked block came (`Turn`): it opens, it takes the place of the answered one from the height of its own row (`Rooms::lets_go` hands the room over), or it swaps with one the person chose. The answered one is drawn by `home/passing.rs` for the 430 ms it folds, without ids and without focus.
- `Rooms` (`sidebar/room.rs`, `sidebar/stay.rs`) can grow a line that turns into another kind (`Placed::is_another_kind`), so a row that becomes a told request does not jump.
- `home/night/` is the ladder: `mod.rs` which tasks of the queue belong to the absence, `scale.rs` the scale and the limits in it, `rung.rs` and `bars.rs` a row, `top.rs` the hours. It needs two tasks with runs, else the rows of before stand. `Morning::stretches` (`ade-core`) brings the runs of a task to the window; a host of before does not send them and gets the rows of before.
- `home/entrance.rs` lets Home enter once: when Usta opens, and with its news after an absence. 600 ms in all.
- `team/score/` is the team over the whole window (`Cockpit::team_is_whole`, the same flag that makes the terminal whole). `team/film.rs` holds the past while the line is pulled. Time and Replay of the Team tab are gone with their code, the tab is a tree.
- `R/en/black/film-1-answer` of 2026-12-26 was made with Reduce motion: the branch of that shoot had no `USTA_MOTION=whole`. It does not show how Home moved.

## Design
- An answer on Home: the chosen option stays, the others and the numbers go in 60 ms, the block stands for 600 ms (`waits::ANSWER_ON_HOME_STANDS`), then it folds. It folds on the curve that opens the next one, 430 ms, and not on the quicker one of leaving: two curves in one column let everything below dip and come back. The name of the next question stands all the way from its row to its place, its words come 90 ms later. Under Reduce motion the answer stands as long and everything else is simply there.
- The sentence of Home is several sentences: one that did not change stands, a new one begins at a third of its ink, so there is no empty frame. It does not rise by 4 px as other new words do, because the words beside it stand on the same line.
- The sidebar: a name is `ink.control` in the regular weight, bright and medium only for the open session and for one that waits for you. The second line is `ink.idle`, on a lit row `ink.quiet`.
- Projects without open sessions fold into one line, "4 more projects" or "5 projects", when there are two or more and somebody has a session. The project whose page is open and one that cannot be found stay in sight. It is remembered, and → and ← unfold and fold it.
- Who else waits on Home takes 52: the name with the project, under it the wish or the question in one line. A command stands there only when all of it fits. Answer is at the right edge, where "Open the chat" stands.
- A row of who works: the sign, the name, the step, segments on one left edge (100 wide, up to eight steps), the time. "3/5" is in the tooltip; the change stands only under Ready.
- **The night** (`tokens/night.rs`): the sentence in `type_display`, then rows of 36: the sign, the name 232, the scale, what came of it 212. A bar is 8 high: `ink.text` proven, `ink.idle` not proven or stopped, `accent.mark` works; a failure has a red line at its end, who waits an amber dot and a hairline to now. The limit is a band of the inset ground through all rows. The order is the order of time. Under 760 a row is 28, the scale 200 and the outcome one word. The question stands under the night. An hour after the return the scale stops growing.
- The action of a row of the night stands in the place of the outcome under the pointer and the keyboard; a click on the row unfolds it.
- **Home enters once** when Usta opens: the sentence, the question 70 ms later, the sections at 140 and 210. After an absence the sentence and what is new, a row every 70 ms, six steps at most. Going to Home during the day moves nothing.
- **The score** (`tokens/score.rs`): rows of 38, the name 144, the task in its bar of 24. A task that does not fit stands after the bar, of who works before it. Waiting for others is dashed, a failure a red line, a question an amber dot. The line of now has a handle of 10: pulled back it is the replay, let go it glides to now over 430 ms. ← → step through time, Space plays, Esc returns, once more closes. Over sixteen rows those of one parent who are done fold, the rest scrolls.
- The words of who works do not shimmer in the score: their bars grow, and that is enough.
