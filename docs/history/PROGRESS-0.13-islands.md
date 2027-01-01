# Usta, history: 0.13.0, the islands

Moved out of `docs/PROGRESS.md` on 2027-01-01 as it stood. History: nobody reads this file whole, grep it. Where it says above or below, it speaks of the one file it came from; `docs/PROGRESS.md` → Where the history is names the file of each part. What is open today stands in `docs/PROGRESS.md`.

### 0.13.0: islands without a sidebar, phones on a cable, a voice, the open issues (2026-12-31)

What each branch of this release decided, measured and left, as its notes said it. "This branch" is the one named in the heading above the line. A later branch may overrule an earlier one: `super/glass-strip` and the two of motion change what `super/glass-home` and `super/glass-command` say about the sidebar, the heads and what travels; `cursor/b41-walk-leftovers-b26f` does what `super/backlog-walk-leftovers` left about a young stash and a deleted file; the third batch of issues goes on where the install branches stopped. Where that is so, the line says it.

**Home as islands** (`super/glass-home`)

*How it is built*

- **The lay.** `home/lanes.rs`: `Lay::of(room, gap)` says how many lanes lie across, how wide each is and whether the overview has room. `room` is what the centre gives Home (`home::room`), so one rule holds beside the sidebar and without it.
- **One list, three lanes.** The items of Home are still one list in one `Rooms`, so a session that changes its section leaves one place and comes to another and the engine of PR 60 moves it. `Item::lane()` says where an item lies; `Flow::rows` hands the drawn lines out to the lanes. A block that comes or goes across lanes is clipped in each lane by itself; a row that only moves is not drawn twice.
- **A lane is no parent of its islands.** A lane has no element id of its own: its bounds are told by an empty child (`home-lane-…`). With an id on the lane the path of every island would change with its lane, and whatever an island keeps by its path (the turn of its sign, its hover, the motion of its words) would begin anew. `finishing::the_tick_of_a_turn_that_ended_comes_and_then_stands` was red until this.
- **Every item is an island or a capsule.** `home/line.rs`: `island_frame` lays the sheet (`surface::beneath_an_island`, or the warm one), the plate of the pointer and of the press, and the content; `line_frame` is that for a line of one row. The pieces of one collision are one island: `surface::Joint` says which corners and sides a piece has. `Item::room()` is the height of an item and the gap under it.
- **The session island** is `home/row.rs`, the waiting one `home/waiting.rs`, the open question `home/ask.rs`, with the ids, the keys and the acts they had. The answer that folds away has a sheet of its own now (`home/passing.rs`): it lay on the pane before.
- **Capsules.** `home/capsule.rs`: `Head` is a heading as a capsule of `glass.chrome`. `Working` and `Ready` head their lanes while Home has anything to show.
- **The overview** is `home/overview/`. The branches are drawn with the painter of the commits tree: `commits::flowing` and `commits::trunk` use its bend, its dot and its line (`commits/paint.rs`). The wish of the person for the overview is `Frame::overview`: `None` is "as it fits", `Some(false)` is put away where it would fit, `Some(true)` is called where it would not. `Cockpit::toggle_panel` turns it while Home is shown.
- **The centre is bare on Home.** `Slides::between` takes no material there (`surface::bare`), so the islands lie on the glass of the window. The first start and the reading of the history keep the pane of the centre as before.
- **Readability.** `Glass::sheets()` now also lays the plates over a card on the field and the warm sheet on the field, with its rows and its held rows. So the rule that moves the inks and its tests see every sheet Home paints: `every_ink_reads_on_every_island_…` and `every_session_ink_and_every_pill_reads_…` hold 24 plated sheets and 32 warm ones in six looks over four desks. No ink of Black moved by it: `quiet` is `#aeaeae` as before.
- **The warm island beside a card.** On the field a waiting island stands 6 at least (CIE76) from a plain card beside it, over every desk, in six looks and both stops (`warm::what_waits_is_one_warm_sheet_…`).
- **The levels of text on `Clear`.** `pairs::held_apart` moves `soft` until it stands 5 (CIE76) from `text` and from `quiet` and still reads no worse than `quiet`. `warm::the_three_levels_of_text_stay_apart_on_glass` holds it on both stops now; without the rule Graphite stands at 2.4 on `Clear`.

*Where the spec was wrong or was not followed*

- **The widths of the table are widths of a window without the sidebar.** With today's sidebar a window of 1440 leaves Home 1164. So the rule is said in the room Home has: the overview as drawn (400, lanes 372 : 324 : 304) from 1424; 320 wide while three lanes of 264 fit beside it, from 1136; three lanes without it from 984; two while each has 264; else one. Without the sidebar that is the table of the spec at 1440, 1184, 1000 and 880.
- **The overview leaves under 1152, not under 1184** (window without the sidebar), so that a window of 1440 with the sidebar keeps it. `home_islands::beside_the_list_of_sessions_…` holds that.
- **Checks of seven days are not there.** The window holds no history of checks by day. The island shows the last check of every session on Home (`gate_status`), one bar each. A history needs a read of the store.
- **Spend by week and by project is not there.** The island shows the two limits the bar shows and the sum of what the sessions on Home say they cost. The week by project is read from the store only in Settings → Usage.
- **The trunk has a name only when git said one** (`GitView::base`, when all read sessions agree). `main ↑2` of the mock is not drawn: the window does not know what the trunk has that is not pushed. A session whose branch is the trunk is not listed.
- **The first start is not an island of 560.** It keeps the pane it has, whole; the picture shows it.
- **The branch at work has still dashes.** That they run is the motion of a later step.
- **The dots of a working sign do not run on Home.** Each island is a view of its own, and one working agent may wake one view a step (`one_tick::`).

*Decisions taken alone, and what each costs*

- **The overview comes over the lanes by `cmd-j`,** as the spec says, and the same key puts it away in a wide window. Before, `cmd-j` on Home folded the panel of sessions unseen; it no longer does that from Home. `home_islands::the_overview_is_the_panel_of_home_…`; picture `variants/black-home-overview-on-call-1000x800.png`.
- **The field of code leaves Home.** Seen before: faint glyphs left and right of the page that were lit near the pointer and drifted while an agent worked. Not seen any more on Home. No act is lost. Its three tests (`field::`) stand in a session now; `one_tick::home_has_no_background_to_wake_…` and `motion::a_working_agent_breathes_in_its_session_…` say that Home stands still.
- **Away follows under `Ready`, the queue under the sessions that are ready.** On 1440 × 900 without scrolling: three sessions that ended meanwhile and the line of the quiet projects (`after/black-home-away-1440x900.png`); the head of the queue and six tasks with `Add a task` (`after/black-home-queue-1440x900.png`, the schedules begin at the fold).
- **Four islands of a section, then `N more`.** Six islands are 792 high and pushed `N more` out of a window of 900. `pressed_home::the_line_of_more_sessions_lets_go_too` and two tests of `home_keys::` were red with six.
- **A waiting island has no hairline on glass,** as the second step built it; without glass it has the hairline of a card, and the open question the amber one (`variants/*-reduce-transparency.png`).
- **The lines changed are said on a working island too.**
- **The headline names the one that is ready more often:** it has up to three lines in the overview.

*Colours that tell sessions apart*

On an island the colour of a session is in four small flat places: the nine dots, the mark of what its agent does, the pill `Working` and the step under way of its line; and in the overview in the line and the dot of its branch and its pill. It is never a fill of an island, a border or a light. The state is always said by the word of the pill and the shape of the mark as well. Pictures: `after/*-home-1440x900-desk-{white,black,picture}.png`.

*After the review of the pull request*

- **The called overview took no clicks: an island under it answered.** `surface::island(Material::Overlay)` occludes now, so no sheet that covers islands can forget it. `home_islands::the_overview_is_the_panel_of_home_…` clicks through it and stays on Home.
- **Three things were said and held by no test.** Now: `home_overview::the_overview_says_what_the_sessions_of_home_stand_at` (a check that fell is no pass, a row for every branch, each limit once, a cost only when there is one), `home_overview::the_capsule_of_a_lane_says_how_many_it_holds_as_the_sentence_does`, `home_overview::home_lies_on_the_glass_of_the_window_and_its_islands_ask_for_no_frames`. Each was seen red under its mutation. `…folds_after_four` names 4. `an_island_is_as_fresh_as_a_full_redraw_…` held nothing its neighbours do not hold and is gone.
- **How to catch this next time** (the third time a thing said of the look had no test; not built here, an hour did not do it): every line of `## Changelog` in a note of a branch ends with the name of the test that holds it, and a test of `ade-core` beside `feature_map` fails when such a name is no `fn` under `crates/`. A line without a test says `no test:` and why, and review reads only those.
- **Not done of what the review asked:** what ended meanwhile is not moved above the lanes in a window of 880 (it stands under `Ready`, at the fold); the wide form of the tasks of the queue (`Leaf::Annotated` in `home/queue/`) is dead code and still there; the names and conditions of the tasks of the queue are still cut in a lane; the property of the clock of PR 60, "it goes on when its first listener left the screen", is held by no test since the field left Home; an empty lane keeps its room, so that an island that comes moves no other lane.

*Known*

- Over a black desktop in the dark look the window is still dark with coloured marks and the dark slab of the sidebar; that goes with the step that takes the sidebar away.
- Not seen by anybody: the real blurred window.
- One long line (a commit sent nowhere, the name of a task of the queue) is cut in a narrow lane; its whole text is in its label for the screen reader.
- An empty lane keeps its capsule and its room.
- The head band of 52 above the lanes is empty while the sidebar is shown: the strip of a later step stands there.
- A task of the queue leaves room at its right for the buttons of the pointer, so its name is cut earlier than the island is wide.

*Words for a reader of Kazakh (Б-12)*

`home`: `limits` «Лимиттер», `overview` «Шолу», `branches` «Тармақтар», `branches_into` «{base} тармағына баратын тармақтар», `checks` «Тексерулер», `checks_told` «{all} ішінен {passed} өтті», `spend` «Шығын», `spent_by_these` «Осы сессияларға ≈ ${dollars}».

**The command island** (`super/glass-command`)

*How it is built*

- **The island of Home** is `home/command.rs`. `island(cockpit, gap, …)` lays a capsule of `glass.chrome` (`surface::capsule`) under the scrolled lanes; `Home` places it with one line. Where it stands and whether it has grown is kept in an entity of the window's keyed state (`Stood`), named to the rest of the app by a global that holds it weakly: when Home is not drawn the state is gone, and `command::stands(cx)` says `None`. So the palette knows without asking the shell whether there is an island to grow out of.
- **The palette is its own layer.** The kit's dialog still holds what makes it modal (the trap of the keyboard, `Escape`, `has_active_dialog`), but its surface is empty and has no size. The palette draws one layer over the whole window (`command_palette/grown.rs`, `deferred(anchored())`): the scrim (`ground.scrim`, which takes every click beside the sheet) and the sheet, `surface::island(Material::Overlay)`.
- **Its motion.** `Comes` remembers where it came from (`from`: the bounds of the island, or nothing), when (`since`: nothing when a key called it) and when it began to leave. From the island: left, top, width, height and the radius go from the island to the place of rest over `OPENS` on the curve `Edge::shown` (no overshoot), and back over `LEAVES`; a turn half way goes on from where it is (`turned_at`). Without an island: 8 from above and the ink over `BASE`. The scrim comes and goes over `BASE`. Frames are asked for only while it is on its way.
- **Its height** is the height of what it holds. The sheet measures it while it moves (`tall`), so the growth ends at the height of this very list; at rest the sheet has no height of its own and follows the list.
- **The door to a new session** is `foot::foot`: the note of the palette at the left, the door at the right. `Palette::tells` closes the palette and opens `new_session::open_with` with what stands in the field. `cmd-enter` is caught on the sheet.
- **The centre is bare for a session.** `Shell::render` gives `Slides::between` no material while chats are shown (`is_bare`), as Home has it since step three. `SessionView` paints its own sheets in normal flow, so nothing waits a frame for a measured height: `island::on_its_sheet` lays the chat on `surface::rimmed_at(Material::Pane, seam, …)` (`ids::ISLAND_CHAT`), and `island::island_of_the_field` lays the box on `surface::beneath_a_field` (`ids::ISLAND_COMPOSER`, its sheet `ids::ISLAND_FIELD`) under a gap of `island::gap(window)`.
- **The field of code went into the chat.** The shell still says where its zones lie, but hands them to the session (`SessionView::lies_beside`), which draws `field::field` between its sheet and its text. Drawn by the shell it would lie under the dense sheet of the chat. It stops above the foot of the chat (`foot_of_the_chat`), not above the island.
- **`foot_height()` is the foot of the chat, the gap and the island together,** as before it was everything under the feed; `settling`, `arrivals` and `covered_since` read it unchanged.
- **Where the session lies.** `island::Lies`: `OnTheWindow` in the centre, `InAnIsland` when the chat stands in the panel beside the code (`shows_the_chat_aside`). In an island it keeps the box at its foot, with the top hairline, as before (`composer::Stands::Aside`).
- **The seam.** `surface::Seam`: beside another chat each chat rounds only its outer corners and has no hairline at the seam; the chat behind (`stands_behind`) paints its own sheet too.
- **The question below.** `island::looks_for_what_is_asked` finds, once a frame, the last item that waits for the person; when it is a question that is answered here, `SessionView::stands_below(card)` is true. The row of the feed then draws nothing (`render_item`), and the island draws `cards::question(…, cards::Stands::Below, …)`: the same card with the same ids, keys, guard and focus handles, without its own slip. The island holds the card itself (`hold`, `wake_until_ready`), because a row of the feed that is out of sight is never drawn. The sheet under it is `surface::beneath_what_waits(ids::WAITING_CARD, radius::PANE, true, cx)`.
- **Its motion is the motion of a card that arrives.** `arrivals::opened` (`MotionReveal` over `OPENS`, `Edge::shown`, still at once under Reduce motion) wraps the question in the island as it wrapped the card in the feed. The island grows, the chat is `flex_1` above it and gives way. Its height is measured into `arrivals.tall`, so when the answer comes `close_slip` folds a ghost of that height into the answered line in the feed, with the engine that folded the card in place.
- **Sight and reach.** A question that stands below is always seen (`sights`), and `reach` gives it the keyboard without scrolling the feed.
- **The field keeps its place to the pixel.** Without its top hairline the box in the island has one pixel more above it (`composer::on_an_island`), so its middle lies where it lay.
- **A foot with nothing in it paints nothing.** When the window is short and a card folds the box, the line of the state is given away; the foot of the chat was then 8 high and its fill poked out of the round corner of the sheet.

- **The limit.** `tokens::island::CHAT_KEEPS` is a third. While a question stands on it, the island (with its gap) has `max_h(relative(1 - CHAT_KEEPS))` of the session view and may shrink; the chat is `flex_1` above it. No measured height, so no frame of waiting.
- **What scrolls.** `island::question` lays the whole card of the question (its title, answers and `Answer in terminal`) into `ids::ISLAND_ASKED` (`island-asked`), `overflow_y_scroll` on `Beside.rolls`, with the kit's scrollbar. The row of the box and the side talk are `flex_none` under it.
- **Sight.** `island::Part` is `Answer(n)` or `Acts`. `follows_the_keyboard` looks once a frame which part has the keyboard (`cards/below.rs::part_with_the_keyboard`) and, when it changed, asks for it (`bring_into_sight`); a digit asks for the answer it names. Every answer and the row of acts carries a canvas (`sight_of`) that, when it is the one asked for, moves the scroll by `focus::overshoot`, clamped to what the handle can scroll. While the question still grows the wish is kept, so the answer is followed to the end of the growth.
- **The guard.** A card that moved rests a third of a second before it takes an answer (`cards/rest.rs`). The wheel inside the island moves the card, so it rests, as a card in the feed does. A scroll that a key caused carries the guard along (`Rest::carried`): the person moved it, nothing moved under a hand, and `Enter` right after an arrow answers.
- **The fold of a tall question.** `arrivals::seen_tall` keeps the height the fold starts from no taller than the part of the question that was seen, so the ghost in the feed is not taller than the island was.
- **Arrows from the box.** `composer_keys::bound` asks `cards/below.rs::goes_to_the_answers` before the recall. It answers only while a question stands on the island (`Beside.asked`), the text of the box is empty and no reply is on its way; then, without choosing, it takes the last or the first answer and gives it the keyboard. The keys inside the card are the old ones (`question_key`).
- **The hint.** `composer::keys_of_the_answers` puts `say::composer::arrows_and_enter()` (`ids::COMPOSER_ANSWER_KEYS`, `composer-answer-keys`) at the right of the line of the box while exactly that condition holds.
- **The click.** The row of the box in the island (margins and lower rim are part of it) has the mouse-down of the box (`SessionView::leans_into_the_box`). Under a question only that row has it: a click on an answer must leave the keyboard where it is.
- **The edge.** `composer::edge_of` gives `theme.ring` for a box with the keyboard under a card too; without the keyboard `theme.border` as before. That is the hairline of the island alone, the top line of the box under a question and the top line of the box beside the code.
- **The keys of the island of Home.** `command::typed` answers only while `Stood.focus` itself has the keyboard, so `Enter` on the arrow is the arrow's. The keyboard on the island is its hairline in `theme.ring` (`focus_visible`), as on the island of the message box.
- **The kept task.** `new_session::open_adding` (in `new_session/written.rs`, with `Written`) puts the words after what the form kept, or alone into an empty form, and leaves a linked issue as it is. `open_with`, which replaces, is the demo's.
- **A palette on its way out** stops `Confirm` and every key at its sheet (`Shown.leaves`); the kit dispatches an action before the keys, so both are stopped.

*Readability*

The island of Home is `glass.chrome` on the field, as a capsule of a lane is; the palette is `glass.overlay`, opaque, which is `ground.popover`, the fill it had. Both are held by the pairs and sheets the earlier steps test.

No new composite: the island of the box is `glass.chrome` on the field (the sidebar is that), the island of the question is `glass.card_lit` on the field (the waiting island of Home is that). Both are in `Glass::sheets()` (`plain`, `lit`, `lit_rows`). The kit's hover of the buttons in the box is `ground.hover`, opaque, as on the pane.

*Where the spec was wrong or was not followed*

- **"The list comes after" (`WORDS_WAIT` 90, `WORDS_COME` 170).** The list of the palette is the kit's `Command`, field and rows in one element; the rows cannot be faded apart from the field. The sheet uncovers them as it grows.
- **`glass.scrim`** does not exist in the looks; the scrim is `ground.scrim`, as it was under the kit's dialog.
- **`PALETTE` 640 × 476.** The palette is as high as its list, 420 for the rows at most, and stands a tenth of the window from the top, where it stood. The mock puts it at a sixth.
- **The mock keeps `⌘K` and the arrow in the field of the open palette.** The kit's field takes nothing at its right end. The door to a new session is a line at the foot of the palette instead, and only once something is written.
- **"The command island at the bottom" of the first start** is not built: the first start keeps its page, as the third step left it.
- **The tip line under the island** belongs to the step that takes the sidebar away.
- **"The composer grows upward into the question (… the one light of the screen under it)".** There is no light since step two; the question lies on the warm sheet.
- **`COMPOSER` 104 and `QUESTION` 286 high** are not tokens: the island is as high as its content; it grows with the lines of the message and with the answers.
- **The mock lays the content of the island from its left edge.** The box and the question keep the column of the text of the chat (`sheet.row`), so the margin of the chat goes on through the island.
- **The mock draws a head line "Biometrics asks … Waits 8 m" and plates under the answers.** The question in the island is the card as it was: its title, its answers with the hover they had, the sign and the hour in the margin.
- **"Composer into question … lamp `LAMP_TURNS`"**: no lamp.

*Decisions taken alone, and what each costs*

- **The field of the island holds no text of its own.** The first letter typed on it opens the palette with that letter in it, and the palette's field goes on. One field, not two that must agree.
- **"Tell an agent" is the form of a new session, filled in.** No new thing is sent to an agent: the person sees the task, the project and the agent, and presses `Start`. The arrow of the island at rest is `New session`, the door it already had in the sidebar.
- **The palette grows out of the island wherever the pointer called it on Home,** from `Search` in the sidebar too. There is one command island.
- **`Escape` does not shrink it.** What a key calls and sends away is there and gone in one frame (the rule of PR 60, `palette_comes::from_the_keyboard_…`). Only a click beside it lets it go back into the island.
- **While the palette is open the island is not drawn,** so no second field stands under the scrim.
- **The island does not float over the lanes.** It has a row of its own under them; the lanes scroll above it. A sheet of thin glass over islands would show them through.
- **The island grows; the going back is a fold in the chat.** When the answer comes the island is the box again in the same frame, and the question folds into its line at the end of the feed (a ghost of the card, in the time the card always took to fold). Seen in a film: the ghost stands about where the island's question stood. A shrinking island would have kept the box away from the person for a third of a second.
- **Only the last thing that waits stands below, and only a question.** A second open question above it stays a card in the feed until the last is answered.
- **A question keeps its card in the chat behind another chat and beside the code.** There is no island there.
- **The keyboard is not given to the question by itself,** and a digit typed in the box is a letter: an answer cannot be taken back, and the person types into this very box. From an empty box the arrows go to the answers (decided after the review).
- **Queued messages and the line of the state stay at the foot of the chat,** the strip of variants too; the side talk goes with the box into the island.
- **While a reply is sent and not yet confirmed the island stays warm.**

- **The chat keeps a third, the question two thirds.** In the smallest window (880 × 640) a third is the head of the chat and four lines of what the agent said just before it asked, and the question of the demo (a title of two lines, three answers with their explanations, `Answer in terminal`, the box) stands whole exactly as it did before the limit: it needs 381 of the 399 the island may take. Two fifths, tried first, cut `Answer in terminal` off there. At 1440 × 900 the island may be 565 high: six answers with explanations stand whole. Cost: a question that needed between two thirds and the whole of the middle now scrolls; in a window of 880 with the sidebar and the panel both open the feed keeps 54 px, two lines.
- **The whole question scrolls, not only the answers.** A long title would otherwise squeeze the answers out. Cost: with the last answer in sight the title may be out of it.
- **A letter on an answer belongs to the box.** `cards/below.rs::takes_a_letter_back` puts it after what the box holds and gives the box the keyboard; a digit stays the answer's. Cost: a person cannot reach an answer by typing its first letter.
- **`up` goes to the last answer, `down` to the first.** The answers lie above the box, so `up` reaches the nearest one, and `down` begins at the top as a menu does; inside the card the arrows go round as before.
- **The answers win over the recall of the last message,** only while a question stands on the island and the box is empty. Cost: an earlier message cannot be brought back with `up` until the question is answered. Under a request for a permission, a plan or a question that stays a card in the chat, `up` recalls as before (`question_keys::under_a_request_in_the_chat_the_arrow_up_recalls_as_before`).
- **`Enter` in a box with text does what it did:** while a card is open nothing is sent and the words stay (`SendBlock::CardOpen`); it is never an answer.
- **The hint `↑↓ · Enter` is shown,** muted, at the right of `Answer above first`, only while the arrows really go to the answers. It is the same in the three tongues.
- **A key that scrolls does not make the card rest again; the wheel does.**
- **The island shows a scrollbar of the kit** while it is scrolled or pointed at, as the feed does.
- **`SessionView::shows_card` is public** for the test of "a question below counts as seen".
- **Words from the palette stand after a kept task,** two lines below it. The other ways (ask; refuse the door) cost a question or a dead key. Cost: a person who wanted only the new words has the old task above them and deletes it.

*Held by no test*

- no test: the door `New session with these words` is not offered after a sign of the palette (`>`, `%`, `:`) — the window of the tests has no project folder, so its palette reads no signs; `is_said` is the condition the search of conversations has used since 0.6.1.
- no test: the window cannot be dragged by its head while the palette is open — read from the code, as the review did; the kit's dimming was a drag area, the layer of the palette is not.
- no test: the field of code stops above the foot of the chat (`island::field_beside` passes `foot_of_the_chat`) — the field paints letters on a canvas and a window test sees quads only; `field::no_line_of_code_is_cut_by_the_head_or_the_foot` holds the cut for a foot it is given, nothing holds that the chat gives its own.
- no test: the answer the keyboard went to is followed while the island still grows (`Sight.still_grows`) — the growth cannot be told apart from the scroll in a window test without a clock of frames; that the following ends is held by `composer_blocked::an_enter_that_answered_never_sends_the_draft_too`, which hung while it did not.
- no test: the scrollbar of the island — it is the kit's own.

*For the step that takes the sidebar away*

The two doors of the sidebar that the island stands in for, by id and by act:

| Sidebar today | The island |
| - | - |
| `Search`: `ids::SIDEBAR_SEARCH` (`sidebar-search`), `command_palette::open`, the caps of `OpenPalette` | the field `ids::HOME_COMMAND` (`home-command`): a click or `Enter` calls `command_palette::open`, a letter `command_palette::open_asking` with that letter; the caps of `OpenPalette` stand in it. The action `OpenPalette` (`cmd-k`, `cmd-p`, `cmd-shift-p`) and the menu are untouched |
| `New session`: `ids::SIDEBAR_NEW_SESSION` (`sidebar-new-session`), `new_session::open(cockpit, None, …)`, the hint of `NewSession` | the arrow `ids::HOME_COMMAND_SEND` (`home-command-send`): `new_session::open(cockpit, None, …)`; and with words in the palette `ids::PALETTE_TELL` (`palette-tell`) or `cmd-enter`: `new_session::open_with(cockpit, None, words, …)`. The action `NewSession` (`cmd-n`) is untouched |

What that step has to carry over:

- The island stands on Home only. In a session `Search` and `New session` have no door for the pointer but the sidebar; the strip must bring one (the search capsule, `+` at the end of the pills).
- The palette grows out of the island wherever it was called from on Home: `command::stands(cx)` is all it asks. A capsule of the strip that calls `command_palette::open` gets the same growth for nothing.
- Tests that press the rows of the sidebar and must be restated there: `palette_comes::on_home_the_pointer_lets_the_palette_grow_out_of_the_island` (second half), `palette_comes::in_a_session_the_palette_settles_from_just_above`, `palette_comes::with_reduced_motion_…`, `palette_comes::a_click_on_the_palette_or_beside_it_reaches_nothing_beneath` (it uses `sidebar-new-session` as the thing beneath), `palette::the_search_row_opens_the_palette_and_what_is_first_is_what_enter_opens`, and `support::keys::onto_the_search_row`.
- The keyboard goes back to where it was when the palette closes; the search row keeps a focus handle for that (`Sidebar.finder`), the island its own (`Stood.focus`).

*Full check on a Mac (30 December 2026)*

`./scripts/check.sh` on `b6c6b6b4b`: fmt, clippy, clippy-driver, smoke and sharp green; 6797 tests passed. Two failures also fail alone on `origin/beta` with the same words (`ade-git` `left_locks::a_lock_of_a_git_that_lives_is_left_to_it`, `ade-ui` `git_servers::a_host_with_a_typing_mistake_is_not_kept_either`); not of this branch. Focused Linux run of the slice: 45 of `command_island::` `palette_comes::` `composer_island::` `question_below::` `question_keys::` `second_chances::` green; `SMOKE_OK`. Stills under `/opt/cursor/artifacts/glass-command-proof/`. Ready to merge; the owner merges.

*Review of the bus and bridge repair (30 December 2026)*

Independent review of commit `222b97223` found no required findings. The fix is sound to merge after a green full check. Left optional and can wait: the window still applies its own bus copies a second time (a brief Failed beside a live agent); an older-stamp title, mode or effort change is answered away; `holds_the_bridge` parks both tokio workers and remains a load flake risk for tests.

`origin/beta` with the wrap-up of the backlog is merged in. Linux clippy of `ade-core` free_space needed a platform split for `f_bavail` (already `u64` on Linux, `u32` on macOS).

*The test that was red in the pull request*

`second_chances::a_conversation_that_is_gone_can_be_begun_anew` timed out once on GitHub in its last wait (`the message to go`). It is no fault of this branch: the message box took the words and put them into the queue as it must; the queue never went, because the window and the bridge disagreed about the session for ever. The same test went red the same way on `origin/beta` (1 of 1800 copies under load, the window deaf to a Claude Code that had begun); on this branch 0 of 1260 by load alone. Two orders do it, both built as seams of a test and red without luck on `beta` and here:

- **The window overwrites what the bridge heard, and the bridge keeps silent.** The window takes every copy of a session from the bus as it comes, its own too. A change of the window made before it read the bridge's `SessionStart` copy, but put on the bus after it, comes back to the window after that copy and takes `heard_at` away again. The bridge got the same change, and `Live::learn` dropped it as late when it carried the same millisecond as the bridge's own stamp (`<=`), so nobody said how the session stands. The window stayed at `Goes when Claude Code is ready`. Seam: `Stage::hears_claude_begin` lets the bridge hear Claude Code while the window does not look, then the window changes the effort with its clock held at the bridge's stamp.
- **The bridge learns of an end after the window began anew.** The stamp of the bridge is the time it worked a copy off, the stamp of the window the time it made one. A bridge that was kept busy stamped the end later than the window had stamped `Start again`, and dropped the new beginning as late; the next `SessionStart` then left the session ended, and the window was given `Failed` with the notice of the gone conversation beside a running agent, whose queue never goes. `run_again` of a running agent (ended, then resumed in one millisecond) lost its second copy the same way on every run and was saved only by the copy the window makes when the terminal is attached. Seam: `Stage::holds_the_bridge` keeps both threads of the bridge busy from the resume to the message.

What was changed, all in the bridge and the bus, nothing in the window:

- `EventBus::not_heard_by(&queue)` gives a bus whose words that queue does not hear (the mark the crossing to the host already had). The engine speaks through it, so a room no longer takes what the bridge said itself for a word of the window. Before, its own older `Failed` could end a session that the window had begun anew, because an end is never late.
- `Live::learn`: a copy that ends a session or brings it back to life is never late, since only the window does either and its copies come in order. A copy with the very stamp of the bridge is merged, not dropped: the merge keeps what the bridge knows anyway. A copy that is older and says something else is answered with how the session stands, so the window is never left with a copy the bridge refused.

Tests: `second_chances::a_message_goes_to_a_conversation_begun_anew_before_the_bridge_heard_of_its_end`, `second_chances::a_change_made_as_claude_code_begins_does_not_hold_a_message_back`, four in `ade-bridge` `ended::` (begun anew though learned late, its own word of an end, a change in the same millisecond, an older copy is answered), `ade-core` `bus::a_queue_does_not_hear_its_owner_and_everybody_else_does`. The last wait of the test that was red now says how the session stood (`Desk::stands`, `mac::until_told`).

Left as it is: for a moment the window may still show an ended session beside the agent it has just started (the bridge's older word comes first, the newer one right after). A copy of the window that is older than the bridge's stamp and changes a title, a mode or an effort is still lost, now with an answer that puts the window right at once. The window still takes its own copies from the bus a second time.

Not checked: the whole `cargo test -p ade-ui` after the repair (the modules `second_chances::`, `failures::`, `question_keys::`, `question_below::`, `composer_`, `cards_`, `command_island::`, `palette_comes::`, `whole` were run, and all of `ade-core`, `ade-bridge`, `ade-host`). The one red run on GitHub left only its last line, so which of the two orders it was is not known.

Seen beside, not looked into: once in 50 runs under load the first of the two new tests did not find its message in the queue in the frame right after it was written; 60 further runs with the state printed did not show it again. The test now waits for the row and says how the session stands if it never comes. With 60 to 100 copies of the test binary at once at background priority, 11 of 660 copies never saw their first agent print a word (`claude to be heard: heard at None, on the screen ""`); with 64 threads in one process `queue_form::` timed out in 2 of 6 rounds (`the project to be shown`), on the code of this branch before the repair.

*Known*

- No scene of the demo starts a new session, so the form filled from the palette is held by a test (`command_island::the_send_of_the_island_and_the_words_…`), not by a picture.
- At the very first frames of the growth the sheet is the opaque fill of what covers islands, not the thin glass of the island: it must not show the lanes through.
- The palette asks the toolkit for two frames right after it opens, by a key too. They are the kit's `Command`, which measures its rows; nothing moves in them.
- **There is more warm on the screen.** The sheet of a question is as wide as the chat now: in a window of 1440 without the panel about 1200 × 300 of even warm, where the card in the feed was as wide as the text. To be shown to the owner.
- In the light looks the line of the state at the foot of the chat lies on the opaque page while the sheet is 95 %: over a dark desk the band is seen more than before, because the foot now ends in a round corner above a gap.
- On 880 × 640 the island of Home takes 60 of the height of the lanes: the second session that waits begins lower than it did.
- No scene of the demo asks a question too tall for its island. The pictures `*-question-tall-*` were taken with six answers patched into the demo for the shot and not committed.
- With a mark of the choice (after an arrow) a long answer has less room and may wrap one line more.
- Not seen by anybody: the real blurred window.
- In the light looks the foot of the chat (the line of the state) is the opaque page while the sheet is 95 %: over a dark desk a faint band is seen. It was so since step one, under the whole foot.
- No scene of the demo asks a question with several answers: there is no picture of it; `question_below::several_answers_are_given_in_the_island_too` holds it.
- A click in the 4 points between the shelf of files and the text of the box puts the cursor at the start of the text. It was so before; the test `shelf::a_picture_on_the_clipboard_is_pasted_as_a_file` clicks one pixel beside it.
- When the history is shut (`fault::alone`) the field of code beside it no longer stops above a foot: there is no session view there.

*Words for a reader of Kazakh (Б-12)*

`home`: `command` «Іздеу, команда орындау немесе агентке тапсыру». `commands`: `new_session_with_these_words` «Осы сөздермен жаңа сессия». `composer`: `arrows_and_enter` «↑↓ · Enter», the same in the three tongues.

**Navigation without the sidebar** (`super/glass-strip`)

*How it is built*

- **The strip** is `strip/`: `mod.rs` the view (cached, as tall as `size::HEAD`), `doors.rs` its capsules and doors, `pills.rs` the pills, `lay.rs` the arithmetic of the room (pure, three tests of its own). Sizes are `tokens/strip.rs`. A door is `surface::chrome_row` in a `surface::capsule`; each has a focus handle of its own, so `Tab` walks them in the order they are read.
- **The room of the pills is measured, not guessed.** An empty canvas over the middle of the strip tells its width after the frame; `Lay::of` gives every pill the same room for its name (`Names`, the engine of short names, cuts them), or none, or folds the last ones. The chosen pill is never folded.
- **The plate** is `motion::Plate<P>`, taken out of `sidebar/moves.rs`, which uses it too: one engine for the plate of a list and of the pills.
- **The frame** (`cockpit/frame.rs`) has two parts, the panel and the second chat; `Lead::Sidebar`, the sidebar's width and its part of `fit()` are gone. `projects_open` is a state of the frame that is not kept over a restart.
- **The list of projects** is the module `sidebar/` without its head, its navigation rows, its tip and its floor: `Sidebar::lines` lists by project (`cockpit::groups::by_project`), `foot.rs` holds Commits, Files and Settings. `shell/projects.rs` lays it as `Material::Overlay` over a scrim that swallows the click, hands the keyboard to it and back, and closes it when the page turns. The module keeps its name: its rows, its rooms and its keys are the sidebar's own.
- **Commits and Files** are `PanelTab::Commits` and `PanelTab::Files`. `panel/trees.rs` owns the two trees (`Trees`), which the shell hands to the panel, to the panel in its own window, to the bar and to the strip. Without a session the panel is these two tabs alone (`Panel::alone_with_the_project`), and `Cockpit::has_the_project_beside` asks the frame for it.
- **The heads.** The islands begin right under the strip (`Around.top` is 0). Board, Variants and Code keep the head of a page inside the island; Settings and the page of a project keep a running head over their text.
- **Missed updates** are `bar::What::Missed`; `Facts::must_be_told` brings the bar.
- **The lifted absence.** `Item::tells_the_absence` picks the section `Away` out of the lanes where they are fewer than three, and Home draws it above them in rooms of its own (`ids::HOME_AWAY_ROOMS`).
- **The reason of a task** is measured with `Script::words` in the room of its lane, as the request of a waiting island is; `home::BESIDE_A_TASK` is what a line of the queue takes beside its words.
- **Removed as unreachable:** the wide forms of a task, a schedule and an ended task (`Leaf::Annotated` in `home/queue/`), with four tokens and one id nothing drew.

*The sidebar: every act and where it is now*

| Act in the sidebar | Where now | Held by |
| - | - | - |
| Home row | the eagle of the strip, `cmd-shift-h` | `strip::the_doors_of_the_strip_lead_home_to_the_search_and_to_a_new_session` |
| Search row | the glass of the strip, `cmd-k` | the same |
| New session row | `+` after the pills, `cmd-n` | the same |
| `N need you` in the head | the capsule of the strip, `cmd-shift-a` | `strip::who_needs_the_person_is_counted_in_the_strip_and_one_click_goes_there` |
| Hide and show the sidebar, `cmd-b` | `cmd-b` and `Projects` open and close the list of projects | `projects_keys::cmd_b_calls_the_projects_with_the_keyboard_in_them_and_escape_gives_it_back` |
| Groups Pinned, Needs you, Working | the pills in that order; the lanes of Home | `strip_pills::every_session_has_a_pill_in_the_order_of_the_list_and_the_pinned_one_first` |
| A row: sign, name, what now, steps | the pill (sign, name, dot) with the rest in its tooltip; the island of Home; the row of the list of projects | `strip_pills::a_pill_says_its_session_by_a_sign_a_name_and_a_dot_when_it_waits`, `row_tooltip::the_tooltip_of_a_pill_says_what_its_session_says_now`, `look::a_row_of_the_projects_takes_two_lines_and_a_pill_one` |
| Click a row | click a pill; click a row of the list | `strip_pills::a_click_on_a_pill_opens_its_session_and_alt_opens_it_beside`, `projects_keys::a_click_on_a_pill_or_on_a_row_leaves_the_keyboard_where_it_was` |
| `alt` and a click: open beside | the same on a pill and on a row of the list; `Open beside` in the menu of an island | `strip_pills::a_click_on_a_pill_opens_its_session_and_alt_opens_it_beside` |
| Carry a row onto the chat | carry a pill | `strip_pills::a_pill_carried_onto_the_chat_opens_its_session_beside`, `two_sessions_hands::a_row_carried_to_the_right_half_of_the_chat_opens_there` |
| The menu of a session: right click, dots, menu key | right click and `shift-f10` on a pill; right click, dots and menu key on a row of the list and on an island | `strip_pills::a_right_click_on_a_pill_opens_the_menu_of_its_session`, `projects_keys::the_menu_of_a_session_opens_from_the_keyboard`, `sessions_manage::the_more_button_opens_the_menu_without_opening_the_row` |
| Rename, pin, archive, delete, end, resume | the same menu | `sessions_manage::` (seven tests), `projects::an_ended_session_is_read_from_home_and_resumed_only_by_its_button` |
| `ctrl-tab`, `cmd-shift-]`, `cmd-1` to `cmd-9` | unchanged, over the pills | `keys::keys_step_through_the_sessions_in_the_order_of_the_strip` |
| The plate that glides | under the pills | `strip_pills::a_plate_lies_under_the_open_pill_and_glides_to_the_next` |
| Rows that travel | a pill travels to its new place, built with the step of motion | `strip_order::a_session_that_asks_travels_to_its_new_place_when_no_hand_is_near` |
| Order held under the pointer and with `cmd` | the same for the pills | `strip_order::nothing_changes_its_place_under_the_pointer`, `strip_order::a_pointer_left_over_the_list_holds_it_for_five_seconds_only`, `strip_order::the_numbers_mean_the_same_as_long_as_command_is_held` |
| One stop of `Tab`, arrows, Enter | pills: left and right; the list of projects: up, down, left, right, Enter | `strip_pills::the_pills_are_one_stop_of_the_keyboard_and_left_and_right_walk_them`, `projects_keys::the_list_is_one_stop_however_long_it_is` |
| A project row, its menu, `+`, fold a project | the list of projects | `look::a_quiet_project_opens_its_page_from_the_projects`, `projects::projects_are_registered_once_reordered_and_removed_with_their_sessions`, `projects_keys::right_opens_a_project_with_a_session_further` |
| `N earlier`, `Archived`, `Show more` | the list of projects | `sessions_manage::earlier_sessions_unfold_from_the_store_a_page_at_a_time`, `sessions_manage::an_archived_session_waits_on_its_own_line_and_comes_back`, `projects_keys::earlier_sessions_unfold_and_open_from_the_keyboard` |
| Quiet projects | the list of projects | `projects_quiet::projects_without_sessions_are_one_line_beside_somebody`, `projects_quiet::the_keyboard_unfolds_the_quiet_projects_and_folds_them` |
| The floor Commits | the tab `Commits` of the right island | `commits::the_history_of_the_open_project_stands_in_the_right_island`, `commits_floor::the_command_puts_the_tree_away_and_brings_it_with_the_keyboard` |
| The floor Files, `Files`, `New file` | the tab `Files` | `files_tree::the_commands_bring_the_files_beside_from_any_tab` |
| Fold the floor, drag its border | gone: a tab has the whole island | `commits_floor::the_tree_has_the_whole_island_under_its_head` |
| The queue line | a line of the overview of Home | `queue::the_tasks_of_the_queue_stand_on_home_in_their_order` |
| Missed updates at the foot | a cell of the status bar | `window_feed::a_window_that_falls_behind_says_how_much_it_missed` |
| Settings at the foot | the foot of the list of projects, `cmd-,` | `projects_keys::the_foot_of_the_projects_leads_to_the_settings_and_a_click_beside_sends_them_away` |
| The update sign beside Settings | a door beside the eagle of the strip, which takes the update | `update::look::a_hidden_bar_leaves_the_feather_beside_the_eagle_and_it_leads_to_the_update` |
| The tip line | a line at the foot of Home | `tips::one_hint_at_a_time_and_each_only_once` |
| The limits at the foot | the capsule of the strip, the overview; the bar where the strip has no room or a limit is nearly spent | `strip::the_strip_gives_way_by_the_width_of_the_window` |
| Drag the edge of the sidebar | gone with the column | nothing is left to hold |

*Where the spec was wrong or was not followed*

- **The least window is not 880 by 640 any more.** The strip stands above the islands and costs 44 of height. At 640 the first conflict of a merge and the first message of a chat did not fit. It was 880 by 684 on this branch; the lower heads of the step of motion made it 880 by 678.
- **An island of Home is not carried.** The spec says "drag a pill or an island". On Home no chat is in sight to carry onto; the menu of an island has `Open beside`.
- **Rows did not travel in the strip on this branch.** Since the step of motion a pill that changes its place travels there.
- **The sign of a pill runs** while its session works on Б-47 (`signal::own_running`); with Reduce motion the strip asks for no frames (`strip::the_strip_at_rest_asks_for_no_frames_when_motion_is_reduced`).
- **The tip line is at the foot of Home:** `home::tip_line` is one function.
- **The search and the new session have no rows any more** that the fourth step could replace: its doors on Home (`home-command`, `home-command-send`) come beside the glass and the `+` of the strip. Its tests that press `sidebar-search` and `sidebar-new-session` press `strip-search` and `strip-new-session` here; `Sidebar.finder` of its note is `Strip::stop(Door::Search)`.
- **The popover has its rows "as they are", but lists by project only.** The groups Needs you and Working of the sidebar would say twice what the pills and Home say.

*Decisions taken alone, and what each costs*

- **Names come as room comes** (decided by the lead after the review): the open pill first, then whole names, then shared room, then the first pills alone. The rule that all pills are named or none is gone, and so is the rule that under 1184 the pills are signs.
- **`N need you` is always there when somebody waits,** on Home and with the bar too. Cost: on Home it says what the sentence says.
- **Without a session the right island is only the commits and the files.** `cmd-j` on Home still turns the overview while the island is away; with the island in sight it puts the island away.
- **The commit reader always takes the middle.** Before, in a wide window, it stood beside the chat. Now the tree stays in the right island and the commit is read in place of the chat until Escape.
- **The feather sits on the eagle only without the bar.** One sign at a time.
- **The list of projects swallows the click that closes it.** A click beside it does nothing else.
- **A toast in a session.** Before, the row of the sidebar said what a session waits for and no toast came while the list was in sight. A pill has no room for it.
- **The project leads the reason of a task of the queue** (`harbor_app · next, when a place is free`) and the name has its line alone. Cost: a line of the queue is one text line taller where the two do not fit into one.
- **The page head band is gone for Settings and the page of a project,** which keep a running head; the heads of Board, Variants and Code stand inside the island.

*Tests seen red*

Each by taking the thing away in the source and running the test, then putting it back.

| Taken away | Red |
| - | - |
| the door of Home does nothing | `strip::the_doors_of_the_strip_lead_home_to_the_search_and_to_a_new_session` (Session, not Home) |
| the count of the capsule is one at most | `strip::who_needs_the_person_is_counted_in_the_strip_and_one_click_goes_there` (`1 needs you`) |
| the limits stay under 1000 | `strip::the_strip_gives_way_by_the_width_of_the_window` |
| the panel door does nothing | `strip::the_panel_door_turns_the_panel_of_a_session_and_the_overview_of_home` |
| `Projects` has no focus handle | `strip::the_doors_of_the_strip_are_reached_and_pressed_from_the_keyboard` |
| no dot on a waiting pill | `strip_pills::a_pill_says_its_session_by_a_sign_a_name_and_a_dot_when_it_waits` |
| an empty menu on a pill | `strip_pills::a_right_click_on_a_pill_opens_the_menu_of_its_session` |
| a pill is not carried | `strip_pills::a_pill_carried_onto_the_chat_opens_its_session_beside` |
| left and right walk nothing | `strip_pills::the_pills_are_one_stop_of_the_keyboard_and_left_and_right_walk_them` |
| pills never fold | `strip_pills::pills_that_have_no_room_lose_their_names_and_then_fold_into_more` (1477 wide in 564) |
| the pills in the other order | `strip_pills::every_session_has_a_pill_in_the_order_of_the_list_and_the_pinned_one_first`, `window::the_strip_lists_the_sessions_a_project_folds_its_own_and_a_pin_goes_first` |
| `alt` opens as a click does | `strip_pills::a_click_on_a_pill_opens_its_session_and_alt_opens_it_beside` |
| the plate never glides | `strip_pills::a_plate_lies_under_the_open_pill_and_glides_to_the_next`, `strip_order::the_plate_of_the_open_session_glides_to_the_next` |
| the pointer does not hold the order | `strip_order::nothing_changes_its_place_under_the_pointer` |
| the feather also with the bar | `update::look::a_hidden_bar_leaves_the_feather_beside_the_eagle_and_it_leads_to_the_update` |
| after the review: the scrim does not occlude | `projects_keys::the_foot_of_the_projects_leads_to_the_settings_and_a_click_beside_sends_them_away` (the button beneath is pressed) |
| after the review: every tab beside Home | `commits_open::beside_home_the_island_offers_only_what_needs_no_session` |
| after the review: a carried row leaves the list open | `projects_overlay::a_row_carried_out_of_the_list_closes_it_and_lands_on_the_chat` |
| after the review: Tab is not kept | `projects_overlay::tab_stays_in_the_open_list_and_escape_closes_it_from_anywhere_in_it` |
| after the review: the menu of the rest shows 24 | `strip_names::the_menu_of_the_rest_lists_them_all_with_their_signs_and_says_who_waits` (24 of 33) |
| after the review: the feather does nothing | `update::look::a_hidden_bar_leaves_the_feather_beside_the_eagle_and_it_leads_to_the_update` |
| after the review: the open pill is not named first | `strip_names::the_open_pill_keeps_its_name_and_a_short_name_leaves_its_room_to_a_long_one` |
| after the review: a fallen session has the dot | `strip_names::a_session_whose_checks_fell_has_a_cross_and_not_the_dot_of_a_question` |
| no tooltip on a pill | `row_tooltip::the_tooltip_of_a_pill_says_what_its_session_says_now` |
| `cmd-b` opens nothing | `projects_keys::arrows_walk_the_sessions_and_enter_opens_one` |
| the keyboard is not given back | `projects_keys::cmd_b_calls_the_projects_with_the_keyboard_in_them_and_escape_gives_it_back` |
| no row with the name of the project over a tree | `commits::the_history_of_the_open_project_stands_in_the_right_island` |
| `View` > `Commits` brings nothing | `commits_floor::the_command_puts_the_tree_away_and_brings_it_with_the_keyboard` |
| `Files` brings nothing | `files_tree::the_commands_bring_the_files_beside_from_any_tab` |
| no line of the queue in the overview | `queue::the_tasks_of_the_queue_stand_on_home_in_their_order` |
| the bar counts no missed updates | `window_feed::a_window_that_falls_behind_says_how_much_it_missed` |
| Settings at the foot do nothing | `projects_keys::the_foot_of_the_projects_leads_to_the_settings_and_a_click_beside_sends_them_away` |
| Commits at the foot does nothing | `projects_keys::the_foot_of_the_projects_opens_the_commits_and_the_files_beside` |
| no tip line on Home | `tips::one_hint_at_a_time_and_each_only_once` |
| no toast in a session | `session_toasts::what_a_pill_cannot_say_is_said_over_the_chat_and_home_says_it_itself` |
| a hundred branches at once | `home_overview::past_eight_branches_the_overview_says_how_many_more` |
| an empty tooltip on a waiting island | `home_overview::the_request_of_a_waiting_island_is_told_whole_under_the_pointer` |
| before the repair: the capsule counted the ladder | `home::tests::night::in_the_morning_the_capsule_counts_what_lies_under_it` (`2`, not `1`) |
| before the repair: no capsule of the absence | `home::tests::away::when_only_what_fell_ended_meanwhile_the_absence_still_has_its_capsule` |
| before the repair: the absence under the lanes at 880 | `home::tests::away::a_narrow_window_tells_the_absence_above_its_lanes` |
| the reason of a task on one line | `queue_told::a_long_reason_has_two_lines_under_the_name_and_reads_whole` (18, not 36) |

*Owed*

- **Done on this branch after the review:** five dead `Layout` fields gone; Linux lights room 12px; `tests/all/bar/` split under 400; `Pinned` in the pill tooltip; Commits/Files `panel_tab` kept across restart; queue count and missed updates bring a hidden bar; commit-reader diff clipped to the pane radius; queue reason uses `text_ellipsis`; `+N` menu shares the failed ✕ with the pill; tests for keys/amber of `N need you` from 1184, `aria_selected`/`aria_expanded`, pill keyboard stop, waiting mark for full ink, morning strip count matching the capsule, missed-while-off, queue-while-off, panel-tab memory.

- **Done agent-doable owed tests:** first start keeps the strip alone over the sheet (`first_run::the_first_start_keeps_the_strip_alone_over_the_sheet`); alt-click on a projects row closes the list (`projects_overlay::an_alt_click_on_a_row_closes_the_list_and_opens_beside`); beside pill wears the plate (`strip_pills::a_pill_of_a_session_beside_wears_the_plate_of_glass`); open pill with a variants group (`variants::the_open_pill_of_a_variants_group_stays_chosen`); hover on a pill lights its branch (`commits::a_hover_on_a_pill_highlights_the_branch_of_its_folder`); least window token was 880×684 on this branch; Б-47 holds 678 (`theme::least_window`); `strip::the_strip_at_rest…` asserts the frame count; right-click on the projects scrim closes it; status-bar mutation proofs in `bar/told/tests/hidden.rs` plus forced-bar cells without branch/version. Feature map `sources.md` points at `bar/keys.rs`, `bar/told.rs`, `bar/fit.rs`.

- **First start strip doors:** mock wants eagle, search and settings; backlog asks the owner whether `Projects` belongs there. Skipped until the owner picks the doors.

- **Morning counts:** strip and capsule both say `1` for `a_night` (held by `in_the_morning_the_capsule_counts_what_lies_under_it`); the sentence still says `Two need you` on purpose (failed night step). If a live morning still shows `2 need you` in the strip against `Needs you 1`, that needs the owner with a repro — code paths agree on one session count.

- `far_leaving::who_has_finished_is_only_let_go_when_everything_is_stopped` fell once under load for the reviewer; waits for a real process and file. Run alone here, never red. Not changed.

- The panel in a window of its own shows Commits and Files too, but the window is not glass yet.
- **Words.** No new key. Changed in three tongues: `menu.sidebar` says `Projects` / `Проекты` / `Жобалар`; `commands.sidebar_also` lists what finds it. Gone: `commands.sidebar`, `window.hide_sidebar`, `window.show_sidebar`.

**Islands in motion, lower heads** (`cursor/glass-motion-2dd5`)

*What changed, with its tests*

- Island heads inside a column are `size::ISLAND_HEAD` 46; the strip stays `size::HEAD` 52. `column_head` draws the island height; `strip_head` draws the strip.
- The least window is 880 by 678 (`layout::WINDOW_MIN_HEIGHT`). The strip still costs forty-four over the old edge of eight; six come back from the shorter heads, so the least window sits six under 684.
- `look::one_strip_stands…` holds the shorter heads; `theme::least_window` holds the tokens; `first_chat`, `window_asks`, `editor_merge_layout` and the narrow strip menus use 678.
- A working pill runs its sign on its own `signal::Running` entity, so the strip does not wake on every pulse step. Reduce motion leaves it still. Held by `strip_pills::a_working_pill_runs_its_sign_until_motion_is_reduced`, `strip::the_strip_at_rest_asks_for_no_frames_when_motion_is_reduced`, and `one_tick::`.
- A closing panel leaves as a rimmed island over the middle (`Moving::leaves`), not a solid sheet; the chat glides with it. Held by `slide::the_panel_island_grows_as_it_opens_and_shrinks_as_it_leaves`, `slide::the_chat_glides_to_its_new_place_and_back`, and `slide::with_reduced_motion_the_panel_island_is_simply_there_or_gone`.
- A pill that asks travels sideways to its new place (`strip/moves.rs` + horizontal `Rooms`); Reduce motion puts it there at once. Held by `strip_order::a_session_that_asks_travels_to_its_new_place_when_no_hand_is_near` and `strip_order::with_reduce_motion_a_pill_that_asks_is_at_its_new_place_at_once`.
- A Home card that changes lane travels between the lanes (`home/travel.rs`, session place without section); Reduce motion puts it in the new lane at once. Held by `home::tests::travels::a_card_that_becomes_ready_is_between_its_lanes_mid_travel` and `home::tests::travels::with_reduce_motion_a_card_that_becomes_ready_is_in_the_ready_lane_at_once`.

*State*

- **Done.** Heads of the islands are 46; least window 678 (< 684). Strip unchanged. Working mark is its own entity; `one_tick` stays within a step. Panel leave is an island. Pills travel to a new place. Home cards travel between lanes.
- **Already in the tree from earlier steps:** pill plate glides (`strip/pills.rs` + `motion::Plate`), tab underline glides (`segmented/underline.rs`), panel island opens with `shell/slide.rs` `Edge`.
- **Still owed:** the films, made on a Mac. The plate under a tab came with the second batch of issues.
- Full return to 640 would need heads far below the mock (~46). Six of forty-four is what the mock allows while keeping the same content room the strip raised for.
- Window-share hang: long tests no longer share the machine with short; `ask_frame` asks once per clock step so Comes/travel cannot spin `run_until_parked`; `frame` drains pending animation frames.
- The hover of a pill waits until the pill has come; the travel on Home uses `home::HAIR`.

**Pills that travel** (`cursor/glass-motion-pills-8d70`)

- What changed, with its tests: A pill that changes its place travels 430 ms on the same spring as a row of the list; the others part. Farther than five pill slots it goes out in 60 ms and comes up in its place in 170 ms. With Reduce motion it is simply there. `strip_order::a_session_that_asks_travels_to_its_new_place_when_no_hand_is_near`, `strip_order::with_reduce_motion_a_pill_that_asks_is_at_its_new_place_at_once`.
- The plate under the open pill still glides. While that pill travels the plate hides and the travelling pill wears it.
- **Done.** Strip pills reuse `sidebar::Rooms`; `room()` is the pill width plus `BETWEEN`, so the stacked "top" is the left of the pill. Travellers are drawn absolute, as in the sidebar.
- Working-pill running sign and island leave are unchanged.
