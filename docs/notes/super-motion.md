# super/motion

Motion that is true whichever of the three looks is chosen: no colour, layout, type or radius changed. Each motion has a test that holds it in time and a film from the driver; the lead keeps the films.

## Changelog

- The line that says what an agent does now no longer jumps to its next words. In the list of sessions, on Home and under the chat the old words leave upwards and fade while the new ones come from below; the step beside the clock of the chat does the same. Steps that follow each other too quickly to be read are replaced at once, and so is everything under Reduce motion.
- Another tab of the side panel comes from the side its word stands on, the way the line under the words travels: from the right when you go right, from the left when you go back. A second click while it still comes goes on from there instead of starting from nothing. Chosen from the keyboard (`cmd-shift-g`, `cmd-shift-v`) the tab is simply there.
- A row answers the press, not only the pointer: in the list of sessions, in the lists of the sidebar, on Home and in the tree of commits it stands on a brighter ground from the frame the button goes down until it is let go. Before, a row showed nothing between the press and what the click opened.
- The fill under the pointer no longer jumps when the pointer turns back half way: it goes on from where it is, in both directions.
- The command palette no longer slides down from the top edge of the window. From the keyboard (`cmd-k`, `cmd-p`, `Escape`, `Enter`) it is there and gone in one frame. Opened with a click on Search it fades in over 160 ms and settles from just above its place, and a click beside it lets it go the same way.
- When a turn ends, the tick of the ready session comes: it fades in and grows from a little smaller over a quarter of a second, in the list and on Home, while its words turn beside it. Before, the working sign was replaced by the tick in one frame, and nothing in the lists marked the moment.

## Progress

### What moved before this branch, and what did not

Read from the code on `beta` at `c3f15efea`.

| What | Before | Curve and length |
| - | - | - |
| A new entry of the chat | its room opens, its ink follows; three at once at most, more are simply there | spring `SPRING` 20.9 over `OPENS` 430 ms; ink after `WORDS_WAIT` 90 over `WORDS_COME` 170 |
| A reply | pours word by word | `WORDS` 420, `WORD_STEP` 28 |
| A card that asks | its room opens like an entry, its answers light up while it rests | `OPENS`; `REST` 300 |
| An answered card | folds to one line, the answer comes at 50 ms over 120 | `LEAVES` 360, `SPRING_LEAVES` 24.9 |
| A row that changes its group in the list | travels, the others part; farther than five rows it goes out and comes up | `OPENS`; `WORDS_GO` 60, `WORDS_COME` 170 |
| A row that changes its section on Home | the old room closes empty, the row opens anew in the other section | `LEAVES`, `OPENS` |
| The line under the tabs | glides to the chosen word, turns round where it is | `OPENS` |
| The body of the side panel after another tab | fades in from 4 px below; a second click starts it over from nothing | cubic ease-out over `WORDS_COME` |
| The pointer over a row | the fill fades in and out; a turn half way jumps to the other end first | cubic ease-out over `FAST` 120 |
| The command palette | the kit's default: slides down from the top edge of the window with the scrim, the same backwards | 250 ms, the kit's own bezier, no token of Usta |
| The agent at work | light runs through the words, the eagle shows the kind of work | `LIGHT` 1.8 s, `MARK` 2.4 s on the one tick `STEP` 40 |
| A sign that turns to "needs you" | a ring closes into a dot | ease-out over `TURN` 240 |
| Counts of steps and lines | digits roll | `DIGIT_TURNS` 200, `DIGIT_STEP` 30 |

Where a state changed with no motion though the eye follows it:

- the words "what the agent does now" in the list, on Home, in the line under the chat, in the line of a team, in the row of a helper and in the palette: cut in one frame;
- the step beside the clock under the chat, and the clock itself;
- a row under the pointer has no answer to the press at all, only to the pointer;
- a sign that turns from working to ready, stopped or failed;
- a row that gains or loses its second line (its height);
- a card between the click and the answer of the agent;
- the body of the panel that leaves when another tab is chosen.

### What this branch decided

- **The words of now.** `motion::said_anew` holds the words that stood and the moment they changed. For `NOW_GOES` 90 ms the old words stand above the new ones, fading and rising 4 px; the new ones come from 4 px below over `NOW_COMES` 200 ms on the cubic ease-out. A line that is as wide as its words (the one under the chat) takes the width of the new words in the frame of the change and cuts the leaving ones there, so the clock and the step behind it move once and never over each other; a line that fills its row keeps the leaving words cut exactly as they stood.
- **Only what could be read moves.** Words that stood for less than `NOW_STOOD` 400 ms are replaced at once, and a change half way goes on from where it is with the newest words. A burst of reads therefore costs no frame of its own.
- **GPUI has no blur for content.** The bookmarks show this line changing through a blur. Nothing is imitated: two lines cross for five frames, which is the nearest that can be drawn as is.
- **Under the chat it rides the one tick.** The line there already draws 25 times a second for its light; the turn asks for no frame of its own (`on_the_beat`), so ten agents still draw no more than one (`one_tick`, red at 63 wakeups in two seconds before this). In the list and on Home nothing else moves, so the turn asks for its own frames: at most 200 ms of them after a change that waited 400.
- **A tab of the panel.** `panel/turn.rs` replaces the rise from below. The body fades in over `WORDS_COME` 170 ms on the cubic ease-out while it travels `space::S2` 8 px from the side of its word. A change half way keeps the share it had reached (`began_at`), so opacity never falls back to nothing; only the side turns. What a person does a hundred times a day from the keyboard does not move: `window.last_input_was_keyboard()` at the moment the tab changes. The body that leaves is still cut in its frame: keeping two bodies of the panel alive for a cross-fade would draw both (a diff and a terminal) for 170 ms.
- **A press.** GPUI cannot scale an element, so a press is a ground: `fill::pressed`, the one the tabs and the buttons already use, with no fade, because the answer to a press must not be late. `surface::pointed_row` and the row of a commit take the kit's `.active`. A row of Home cannot: its inner row keeps the focus for the keyboard by `prevent_default` on every press, and GPUI then never marks the outer frame as pressed (seen red in `pressed::a_row_of_home_answers_a_press_in_its_frame`); `motion::pressing` holds it instead, set on the press and let go on the release, inside or outside. The plate under the three dots of a session follows the press of its row (`group_active`), or it would stand out as a dark square.
- **The pointer.** `motion/hover.rs`: the fill keeps the share it had reached when the pointer turns (`Hover::from`). Before, leaving at a third of the way showed the whole fill for a frame and then faded, and coming back fell to nothing first. Length and curve are as they were, `FAST` 120 ms on the cubic ease-out: in its first frame, 16 ms after the pointer came, a third of the fill is there.
- Buttons were not changed: the kit switches their hover and pressed grounds in one frame, which is under 100 ms already, and the rule "buttons never move" stands until a look is chosen. The 29 rows that take a plain `.hover` of the kit (files, the team, the board, slash commands) have no pressed ground yet.
- **The palette.** It was the kit's default entrance, 250 ms from the top edge with a curve of the kit, both ways, also after `cmd-k`. What is called from the keyboard a hundred times a day must not move, so the entrance is chosen in every frame by the last input (`comes_as` in `command_palette/mod.rs`): a key gives `DialogEntrance::None`, the pointer `FadeSlide`, which takes `theme.motion.duration_normal` (`BASE` 160 ms), the kit's `easing_enter` and its short distance of 4 px. Because the kit asks the builder each frame, a palette opened with the pointer and closed with `Enter` is gone at once, and typing while it still comes completes it. The six other dialogs without an entrance of their own (the large picture, the large drawing, the errands) keep the kit's slide: not part of this task.
- **A turn that ends.** The row already travelled to its group in the list (spring, `OPENS`), and its words now turn softly (above). What was missing was the sign. `signal/closing.rs` knew one turn, to "needs you" (a ring that closes); it now knows a second, to `Ready`: the tick comes over the same `TURN` 240 ms on the cubic ease-out, its ink from nothing and its size from `SIGN_COMES_FROM` 0.6, never from a point. An icon of the kit is an SVG, the one kind of element GPUI can scale, so this is as is. Only a session seen at work before gets it; one found ready is simply ready, a shell keeps its own sign, and `Answered`, `Stopped` and `Failed` are still cut. On Home the row still leaves its section empty and opens anew under `Ready`: the place of a row there includes its section, and letting it travel is a change of `home/sections.rs` and `flow.rs` that did not fit this night.
- **A new entry of the chat and a card that asks or is answered were left as they are.** Both already move by the rules of this repository: the room opens by the spring, the ink follows, an answer folds to one line without moving the text above, and `arriving.rs`, `still_text.rs` and `cards_meant.rs` hold that frame by frame. The one gap found there, a card between the click and the answer of the agent, is a state without motion and not a motion that is wrong.
- Not done here: the line of a team, the row of a helper and the palette still cut their words.

### Cost of a frame

- The words of now: during 90 ms one more line of text is shaped and painted, for 200 ms one row (Home, a cached view) or the list of sessions is drawn again each frame. At rest the line is one wrapper deeper than before and asks for nothing.
- A tab of the panel: the whole panel is drawn again for at most eleven frames after a click, as before; nothing is added to a frame. Before, a second click asked for eleven more from the start.
- A press: the window is drawn once on the press and once on the release, which the kit does for every pressed style. The fill under the pointer costs what it did.
- The palette: nothing for a key; for the pointer the window is drawn for about ten frames, fewer than the fifteen of the slide.
- The tick: one icon is drawn again for fifteen frames in the row that owns it, once per turn.
- Measured, debug build, `tests/perf` `idle::` (the two that count frames): a window at rest asks for 0 frames in two seconds on Home and in a chat; with one agent at work 50 wake-ups in two seconds, the one tick, as before this branch. The timed budgets of `tests/perf` were not run: they need a release build, which this night's disk had no room for.

## Design

- `tokens::motion::NOW_GOES` 90 ms, `NOW_COMES` 200 ms, `NOW_STOOD` 400 ms, `SIGN_COMES_FROM` 0.6. No other number is new: the panel uses `WORDS_COME` and `space::S2`, the tick `TURN`, the palette the kit's `duration_normal`, which `look/kit.rs` sets to `BASE`.
- **Words that replace words on their place** take `motion::said_anew(id, text, draw)`: the old ones leave upwards, the new ones come from below, both by `space::S1`. `draw` is called for each of them and is told which one it draws (`Words::Stand`, `Words::Leave`), so that only the standing words are told to the tests. A line that already has the one tick says `.on_the_beat()`; a line that is only as wide as its words says `.hugging_its_words()`.
- **A page among pages that stand side by side** (the tabs of the panel) comes from the side it stands on, `space::S2`, over `WORDS_COME`; from the keyboard it does not move. `panel::turn::Turned` holds it.
- **A row that can be pressed shows the press**, at once and without a fade, on `fill::pressed`. `surface::pointed_row` does it; a row whose inside prevents the default of a press takes `motion::pressing`.
- **A fill that turns back goes on from where it is.** `motion::hover_fill` holds it; a view never writes this itself.
- **A sign that says "it is done" comes, it is not swapped in.** `signal::Flag` knows which turns are shown: to waiting (the ring closes) and to ready (the tick grows from `SIGN_COMES_FROM`), both over `TURN`.
- **What a key calls does not move.** The palette and a tab of the panel ask `window.last_input_was_keyboard()`; the pointer gets the short motion.
- This replaces rule 5 of Motion ("the old ones are cut in the same frame") for a line that says what is done now. Words that open with their frame keep rule 1.
