## Changelog

- A long answer goes exactly as far as the hand scrolls it. An answer longer than about 2,000 Cyrillic letters, a large diagram in it, an earlier page that arrives or a step that leaves the chat no longer throw the text up or down.
- In Changes, a file that the agent adds above the one you read does not move it.

## Progress

- **Why the chat jumped.** `TextViewState` parses a text over 4 KiB in the background, so its row was 45 pt high for a frame and 1,800 to 4,100 pt a moment later. GPUI's list remembers a row and an offset from its top, so whoever scrolled up into such an answer was thrown to its beginning. The state of a text was dropped as soon as its row was out of sight, so every return began anew. A second cause: the list computes a turn of the wheel from the row it painted last, and between two frames an earlier page or a trimmed row changes the numbers of the rows.
- **What holds now.** `crate::steady` wraps GPUI's list. It remembers which rows stood where in the last frame and how far the wheel turned since. After the layout it compares the first whole row with its due place, and lays the list out again (`Window::transact`) only when that differs by more than 0.5 pt. Whatever changes its height above is absorbed above; when rows come or go above, the row is held by its foot, since its own head may change. It holds nothing while the tail is followed, while a row folds, after a jump by code or a drag of the scroll bar, and when the width changes.
- A row whose text is still parsed or whose diagram is only guessed is not measured for good (`set_item_measurement_readiness`), so a short chat of unparsed rows is not taken for its end. The last 48 texts stay parsed. A diagram whose row went out of sight is laid out to its end and kept.
- Whoever changes the rows of the chat above the reader does it inside `Steady::shifts`; whoever leads the reader elsewhere calls `goes_elsewhere` or `goes_to_the_end`, which let go of the place.
- **Numbers**, `tests/all/steady.rs`, a chat of 28 turns with answers up to 9 KB (21 turns in the test that stays), wheel steps of 18 to 320 pt, a jump is more than 1 pt off:

| Run | Before | After |
| - | - | - |
| The whole chat up and down | 15 jumps, the worst 4,099 pt; 10,547 pt of wheel up, 32,672 pt down | 0 jumps in 770 steps, 52,989 pt both ways |
| An earlier page or the wheel between two frames | 8 jumps in 78 steps, the worst 4,054 pt, by the wheel alone 416 pt | 0 in 170 |
| Large diagrams in answers | 12 jumps, the worst 395 pt | 0 in 231 |
| An answer that is being written | 1 jump of 4,099 pt | 0 in 51 |

- **In the program itself**, 110 turns of 30 pt through the demo scene `long` with its report made 10 KB long, filmed at 60 frames a second: before, the picture after 1,800 pt shows the beginning of the report, the rest of it was jumped over; now the text goes line by line. The demo as it is does not show the fault, its longest answer is 3.4 KB and is parsed at once.
- **The price of a frame**, release build on a GitHub Mac, both programs in turns, the median of three medians: the busy chat at 240 pt a frame 5.90 ms before and 5.83 ms after, 95% 11.47 and 11.17; long answers (`tests/perf/answers.rs`) at 240 pt a frame 6.66 and 5.73, 95% 16.87 and 12.90. At 30 pt a frame the runs differ by more than the two programs do (medians 5.63 and 6.13, few samples before, because that scenario often went over the budget first): not settled.
- In Changes the rows are matched by the names of the files from both ends, not by their number.
- Not touched: a long paste (`prompt.rs`) has plain lines whose height is known at once, the conversation in Team is not virtual and only grows at its end. Both were read, neither moves by itself.
- Known: within 1 pt of the end GPUI follows the end again, so a turn of the wheel shorter than that does not leave it.
