# Home, the sidebar and the team, polished

## Changelog
- An answer on Home stands for a moment, then its block folds and the next question comes to its place: nothing jumps any more.
- The sentence of Home says anew only what changed.
- The sidebar is quieter than the page beside it: bright are the open session and the one that waits for you, and projects where nobody is are one line.
- The second question on Home takes two lines, and a row of who works shows its steps once.

## Progress
- `home/held.rs` knows how the asked block came (`Turn`): it opens, it takes the place of the answered one from the height of its own row (`Rooms::lets_go` hands the room over), or it swaps with one the person chose. The answered one is drawn by `home/passing.rs` for the 360 ms it folds, without ids and without focus.
- `Rooms` (`sidebar/room.rs`, `sidebar/stay.rs`) can grow a line that turns into another kind (`Placed::is_another_kind`), so a row that becomes a told request does not jump.

## Design
- An answer on Home: the chosen option stays, the others and the numbers go in 60 ms, the block stands for 600 ms (`waits::ANSWER_ON_HOME_STANDS`), then it folds over 360 ms. The name of the next question stands all the way from its row to its place, its words come 90 ms later. Under Reduce motion the answer stands as long and everything else is simply there.
- The sentence of Home is several sentences: one that did not change stands, a new one begins at a third of its ink, so there is no empty frame. It does not rise by 4 px as other new words do, because the words beside it stand on the same line.
- The sidebar: a name is `ink.control` in the regular weight, bright and medium only for the open session and for one that waits for you. The second line is `ink.idle`, on a lit row `ink.quiet`.
- Projects without open sessions fold into one line, "4 more" or "5 projects", when there are two or more and somebody has a session. The project whose page is open and one that cannot be found stay in sight. It is remembered, and → and ← unfold and fold it.
- Who else waits on Home takes 52: the name with the project, under it the wish or the question in one line. A command stands there only when all of it fits. Answer is at the right edge, where "Open the chat" stands.
- A row of who works: the sign, the name, the step, segments on one left edge (100 wide, up to eight steps), the time. "3/5" is in the tooltip; the change stands only under Ready.
