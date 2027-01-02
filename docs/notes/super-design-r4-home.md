## Changelog

- The night of the queue no longer draws its lines through the words of a task you unfolded.
- With larger text the overview of Home grows, so branches keep their names; where a name needs the room, its count of lines leaves first.
- After you answer on Home, the sentence and the counter of the strip change in the same moment.
- On Home the bar at the bottom no longer repeats how many tasks are in the queue.
- Ending a session that works says what stays: the conversation, or only the files.
- The tabs of the sessions are named in order and stop at the first name that does not fit, so no single tab in the middle has a name.
- The menu of the tabs that did not fit is wider when the names need it.
- In the palette, the messages you can go back to have a section of their own.
- On a narrow card of Home the road of steps leaves whole instead of pushing the time over the edge.
- A long block under the chat, such as the screens before and after, scrolls in a low window instead of losing its buttons and the round corners of the chat.
- In Settings every word to press at the right ends on one line, and a report shows by a line that more of it goes along.
- Lines of Settings, the update, the week and the queue are shorter and plainer in Russian and Kazakh.

## Design

- **The drawing of the night never lies under unfolded words** (`home/night/rung.rs`): the band of a limit, `now` and the line of the moment end where the details begin and go on in the next row. A row of the night is a whole number of points at every size of text, so the band is one piece.
- **The overview grows with the text** (`home/lanes.rs`): `OVERVIEW` and `OVERVIEW_LEAST` times the scale of the text, as long as every lane keeps `COLUMN_LEAST`. In a row of a branch the count of lines leaves first, the name is cut last.
- **Names in the strip go strictly in order**: the open pill, those that wait, the others. They stop at the first one that has no room; a short name further on does not take what is left. This overrules "a short name taking what it needs".
- `widgets::as_many_as_fit` is the row in which a part goes whole: what does not fit wraps under it and is not seen. A part that must leave alone stands behind an empty first child.
- **The foot of the chat shrinks and scrolls** (`ids::CHAT_FOOT`), it never reaches over the foot of its island. A knock-out that is cut by its island has square corners.
- A word button at the right edge has `mr(-press::PAD)`, in Settings held by `words_at_the_right_end_on_one_line`.
- A page that lies on the window itself is cut above from edge to edge (`page::scrolled_on_the_window`), a page inside an island between its corners.
- On Home the bar leaves out the queue, as it leaves out the agents.
