# super/glass-home

The third step of the look «Острова»: Home is islands of sessions in lanes by attention, with an overview island beside them. The sidebar, the three column heads and the bar stay as they are; the command island and the strip come with the next steps.

## Changelog

- **Home is islands in lanes.** Three lanes stand side by side under flat capsules with a name and a count: `Needs you`, `Working`, `Ready`. Every session is an island of its own: its sign and its project, the mark and the pill of its state, its name, what it does now, its steps or its line of work in its own colour, the lines it changed, how long, and its one next act as a button (`Answer`, `Review`, `Push`, `Compare`, `Open`).
- What waits lies on the warm sheet in the first lane: the open question with its answers at the top, every other session that waits under it. A click on one of those opens its question in place of the first.
- **An overview island** stands at the right of a wide window: the sentence of Home in large type, the branches of the sessions, each with the pill of what it stands at and its line in the colour of its session (dashes while it works), the last check of every session as one bar each, the limits of the plan, what the sessions on Home cost, and how many tasks the queue holds. `cmd-j` puts it away and gives its room to the lanes. Where it has no room, `cmd-j` calls it over the lanes as an opaque island with a shadow, and `esc` or `cmd-j` sends it back; the sentence then stands on an island above the lanes.
- The queue with its tasks and its schedules, what ended while the person was away, the sessions at rest and the quiet projects follow under `Ready`. Unsaved files, collisions and commits that are sent nowhere stand in `Needs you`. The ladder of the morning stands above the lanes, as wide as they are together.
- A window that gives Home less room lets the overview go first, then lays two lanes with `Ready` under `Working`, then one. Beside the sidebar a window of 1440 keeps the overview, 320 wide.
- A lane shows four islands of a section and folds the rest under `N more`; it was six rows.
- Left and right go from lane to lane; up, down, Home, End, Enter and the menu key work as before, and the keyboard comes to what waits first.
- The line of a collision takes as many lines as it needs to name both sessions whole, three at most.
- The pill of a working session says `Working` of one (`Работает`), not of many.
- On the stop `Clear` of the glass the three levels of text stand apart again in every look.
- **Gone from Home:** the faint field of code beside the page, which was lit near the pointer and drifted while an agent worked. Nothing but islands lies on the glass of the window. No act went with it. It stays beside a chat whose panel is put away. Home now draws no frames while agents work.
- What ended while the person was away stands under `Ready`; it stood above `Working`. A session that fell meanwhile lies in `Needs you`, and the capsule of `Needs you` counts what the sentence counts.
- The request of an island that waits is read whole: it wraps to three lines at most, and the pointer tells the rest.
- The overview names limits `Limits`; `Spend` stands only over a cost. Branches stand by project, each project with a trunk of its own; past eight it says how many more.
- The amber dot of `Needs you` is there only with a number.

## Progress

### How it is built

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

### Where the spec was wrong or was not followed

- **The widths of the table are widths of a window without the sidebar.** With today's sidebar a window of 1440 leaves Home 1164. So the rule is said in the room Home has: the overview as drawn (400, lanes 372 : 324 : 304) from 1424; 320 wide while three lanes of 264 fit beside it, from 1136; three lanes without it from 984; two while each has 264; else one. Without the sidebar that is the table of the spec at 1440, 1184, 1000 and 880.
- **The overview leaves under 1152, not under 1184** (window without the sidebar), so that a window of 1440 with the sidebar keeps it. `home_islands::beside_the_list_of_sessions_…` holds that.
- **Checks of seven days are not there.** The window holds no history of checks by day. The island shows the last check of every session on Home (`gate_status`), one bar each. A history needs a read of the store.
- **Spend by week and by project is not there.** The island shows the two limits the bar shows and the sum of what the sessions on Home say they cost. The week by project is read from the store only in Settings → Usage.
- **The trunk has a name only when git said one** (`GitView::base`, when all read sessions agree). `main ↑2` of the mock is not drawn: the window does not know what the trunk has that is not pushed. A session whose branch is the trunk is not listed.
- **The first start is not an island of 560.** It keeps the pane it has, whole; the picture shows it.
- **The branch at work has still dashes.** That they run is the motion of a later step.
- **The dots of a working sign do not run on Home.** Each island is a view of its own, and one working agent may wake one view a step (`one_tick::`).

### Decisions taken alone, and what each costs

- **The overview comes over the lanes by `cmd-j`,** as the spec says, and the same key puts it away in a wide window. Before, `cmd-j` on Home folded the panel of sessions unseen; it no longer does that from Home. `home_islands::the_overview_is_the_panel_of_home_…`; picture `variants/black-home-overview-on-call-1000x800.png`.
- **The field of code leaves Home.** Seen before: faint glyphs left and right of the page that were lit near the pointer and drifted while an agent worked. Not seen any more on Home. No act is lost. Its three tests (`field::`) stand in a session now; `one_tick::home_has_no_background_to_wake_…` and `motion::a_working_agent_breathes_in_its_session_…` say that Home stands still.
- **Away follows under `Ready`, the queue under the sessions that are ready.** On 1440 × 900 without scrolling: three sessions that ended meanwhile and the line of the quiet projects (`after/black-home-away-1440x900.png`); the head of the queue and six tasks with `Add a task` (`after/black-home-queue-1440x900.png`, the schedules begin at the fold).
- **Four islands of a section, then `N more`.** Six islands are 792 high and pushed `N more` out of a window of 900. `pressed_home::the_line_of_more_sessions_lets_go_too` and two tests of `home_keys::` were red with six.
- **A waiting island has no hairline on glass,** as the second step built it; without glass it has the hairline of a card, and the open question the amber one (`variants/*-reduce-transparency.png`).
- **The lines changed are said on a working island too.**
- **The headline names the one that is ready more often:** it has up to three lines in the overview.
- **`Since` of `home-lanes` and `home-overview` is `0.13.0`,** the next version by assumption; who releases corrects it.

### Colours that tell sessions apart

On an island the colour of a session is in four small flat places: the nine dots, the mark of what its agent does, the pill `Working` and the step under way of its line; and in the overview in the line and the dot of its branch and its pill. It is never a fill of an island, a border or a light. The state is always said by the word of the pill and the shape of the mark as well. Pictures: `after/*-home-1440x900-desk-{white,black,picture}.png`.

### After the review of the pull request

- **The called overview took no clicks: an island under it answered.** `surface::island(Material::Overlay)` occludes now, so no sheet that covers islands can forget it. `home_islands::the_overview_is_the_panel_of_home_…` clicks through it and stays on Home.
- **Three things were said and held by no test.** Now: `home_overview::the_overview_says_what_the_sessions_of_home_stand_at` (a check that fell is no pass, a row for every branch, each limit once, a cost only when there is one), `home_overview::the_capsule_of_a_lane_says_how_many_it_holds_as_the_sentence_does`, `home_overview::home_lies_on_the_glass_of_the_window_and_its_islands_ask_for_no_frames`. Each was seen red under its mutation. `…folds_after_four` names 4. `an_island_is_as_fresh_as_a_full_redraw_…` held nothing its neighbours do not hold and is gone.
- **How to catch this next time** (the third time a thing said of the look had no test; not built here, an hour did not do it): every line of `## Changelog` in a note of a branch ends with the name of the test that holds it, and a test of `ade-core` beside `feature_map` fails when such a name is no `fn` under `crates/`. A line without a test says `no test:` and why, and review reads only those.
- **Not done of what the review asked:** what ended meanwhile is not moved above the lanes in a window of 880 (it stands under `Ready`, at the fold); the wide form of the tasks of the queue (`Leaf::Annotated` in `home/queue/`) is dead code and still there; the names and conditions of the tasks of the queue are still cut in a lane; the property of the clock of PR 60, "it goes on when its first listener left the screen", is held by no test since the field left Home; an empty lane keeps its room, so that an island that comes moves no other lane.

### Known

- Over a black desktop in the dark look the window is still dark with coloured marks and the dark slab of the sidebar; that goes with the step that takes the sidebar away.
- Not seen by anybody: the real blurred window.
- One long line (a commit sent nowhere, the name of a task of the queue) is cut in a narrow lane; its whole text is in its label for the screen reader.
- An empty lane keeps its capsule and its room.
- The head band of 52 above the lanes is empty while the sidebar is shown: the strip of a later step stands there.
- A task of the queue leaves room at its right for the buttons of the pointer, so its name is cut earlier than the island is wide.

### Words for a reader of Kazakh (Б-12)

`home`: `limits` «Лимиттер», `overview` «Шолу», `branches` «Тармақтар», `branches_into` «{base} тармағына баратын тармақтар», `checks` «Тексерулер», `checks_told` «{all} ішінен {passed} өтті», `spend` «Шығын», `spent_by_these` «Осы сессияларға ≈ ${dollars}».

## Design

For `docs/DESIGN.md`, "The look in seven rules":

1. added: on Home the centre has no sheet; islands lie on `glass.window`. A view asks `home::line::island_frame` or `line_frame`, `surface::capsule` for a heading and `surface::island(Material::Overlay)` for what comes over the lanes, and names no fill.
5. added: on an island the colour of a session is in its sign, its mark, its pill and its line; in the overview in the line of its branch.
7. added: islands of one lane keep 8 apart; lanes keep the gap of the window (8, or 4 under 1000).

For the section "Glass", sizes. `tokens::island`: `COLUMN_LEAST` 264, `OVERVIEW` 400, `OVERVIEW_LEAST` 320, `DRAWN_FROM` 1424, `THREE_FROM` 984, `SHARES` 372 : 324 : 304, `PAD` 12. `tokens::home`: an island of a session is 118 high, a capsule 28, a row of a branch 34, a bar of a check 6; `ROWS_AT_ONCE` is 4.

The rule of the tests, added: every ink reads on a card on the field under the pointer and held, and on the warm sheet on the field and on a row of it; the warm island stands 6 from a card beside it; text, soft and quiet stand 5 apart on `Tinted` and on `Clear`.
