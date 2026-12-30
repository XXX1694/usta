# super/glass-command

The fourth step of the look «Острова»: the command island. A field at the foot of Home out of which the palette grows; in a session the message box as an island of its own; the question of an agent standing on that island. The sidebar, the three column heads and the bar stay as they are; the strip and the pills come with the next step. The branch stands on the third step (`super/glass-home`).

## Changelog

- **A command island at the foot of Home.** Under the lanes, centred on them, lies one field on a sheet of chrome glass, 640 wide where there is room: `Search, run a command or tell an agent`. A click on it, `Enter` on it, or a letter typed on it opens the command palette; the arrow at its right opens the form of a new session. `Tab` comes to it after the lanes, and it shows the keyboard with one hairline of the accent.
- **The palette grows out of the island.** Called with the pointer on Home it grows from the island to its place, and a click beside it sends it back into the island. Called with `cmd-k` it is there in its first frame, and `Escape` takes it away at once. While it is open the island is not drawn: it is the palette. In a session, where there is no island, it settles from just above as before. With Reduce motion it is simply there.
- **The palette is a sheet of its own now:** opaque, round by 14, with the one neutral shadow, over a dimmed window. A click on it or beside it reaches nothing beneath.
- **Words in the palette can become a new session.** Once plain words are written (no sign of the palette before them), the foot of the palette offers `New session with these words` (`cmd-enter`): the form of a new session opens with these words as its task. A task that was left in the form is kept: the words stand after it, and never twice. Nothing goes to an agent before `Start` there.
- `Enter` and `Space` on the arrow of the island open the form of a new session; the island hears keys only while the keyboard is on the island itself.
- A palette that goes back into the island hears no key on its way: `Enter` opens nothing.
- **The message box is an island of its own.** In a session it lies on a sheet of chrome glass under the chat, as wide as the chat and a gap below it (8, or 4 in a window under 1000). The chat ends above it with the line of the state at its foot. The hairline of the island takes the accent while the keyboard is in the box; nothing glows.
- **A question grows out of the message box.** An open question of the agent no longer stands as a card in the chat: it stands on the place of the box, on the even warm sheet, and grows upward out of it while the chat gives way. The box stays under the answers and says `Answer above first`. Everything that answered a question answers it there: a digit, arrows and Enter, a click, `Reply` for several answers, `Answer in terminal`. Once answered, the box is back at once and the question folds into the chat as one line with the answer.
- A request for a permission, a plan, a question that moved to the terminal, the chat behind another chat and the chat beside the code keep their card in the chat; the island then stays folded as before.
- Beside another chat the two chats are one dense sheet with a seam; the island lies under the chat that has the keyboard.
- Without glass (Reduce transparency, Increase contrast, glass off) the island of the question is a plain card with an amber hairline, and the island of the box a plain strip with its hairline.
- **Corrected in the map of features:** in the scene `question` a digit answers only after `cmd-shift-a` brought the keyboard to the answers; before that it is typed into the box. That was so before this step too (probed in both layouts).
- **A tall question keeps to its island.** The chat above a question always keeps a third of the middle. A question that needs more than the other two thirds scrolls inside its island: the wheel scrolls it, the arrows, a digit and `Tab` bring what they go to into sight, and the message box stays under it, inside the window. (Before: the island grew without a limit, the chat shrank to nothing and the last answers lay under the edge of the window.)
- **From an empty message box the arrows go to the answers.** While a question stands on the island, `up` in an empty box puts the keyboard on the last answer (the nearest one) and `down` on the first, and chooses nothing: the first `Enter` there chooses the answer, the second sends it; a further arrow chooses the next one. So an arrow and `Enter` in one move send nothing. A letter typed while the keyboard is on an answer goes back into the box, with the letter. The box says so at its right: `↑↓ · Enter`. In a box with text the arrows move in the text and `Enter` stays with the text, as before. A digit typed in the box is still a letter. `cmd-shift-a` and a click work as before.
- **A click anywhere on the island of the message box gives it the keyboard:** the margins beside the column of the text and the lower rim too.
- **Under a request the keyboard in the box is one hairline of the accent.** It was the colour of the ink, the brightest thing on the screen.
- **A message written while Claude Code starts is not left waiting for ever.** Rarely, after `Start again`, after a new run that followed a sign-in, or when something was changed in the window in the very millisecond in which Claude Code began, the message stayed under `Goes when Claude Code is ready` although Claude Code was ready, or the notice of the conversation that is gone came back beside the agent that had just been started. It was so before this branch too. Now the window and the bridge agree again by themselves, and the message goes.

## Progress

### How it is built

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

### Readability

The island of Home is `glass.chrome` on the field, as a capsule of a lane is; the palette is `glass.overlay`, opaque, which is `ground.popover`, the fill it had. Both are held by the pairs and sheets the earlier steps test.

No new composite: the island of the box is `glass.chrome` on the field (the sidebar is that), the island of the question is `glass.card_lit` on the field (the waiting island of Home is that). Both are in `Glass::sheets()` (`plain`, `lit`, `lit_rows`). The kit's hover of the buttons in the box is `ground.hover`, opaque, as on the pane.

### Where the spec was wrong or was not followed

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

### Decisions taken alone, and what each costs

- **The field of the island holds no text of its own.** The first letter typed on it opens the palette with that letter in it, and the palette's field goes on. One field, not two that must agree.
- **"Tell an agent" is the form of a new session, filled in.** No new thing is sent to an agent: the person sees the task, the project and the agent, and presses `Start`. The arrow of the island at rest is `New session`, the door it already had in the sidebar.
- **The palette grows out of the island wherever the pointer called it on Home,** from `Search` in the sidebar too. There is one command island.
- **`Escape` does not shrink it.** What a key calls and sends away is there and gone in one frame (the rule of PR 60, `palette_comes::from_the_keyboard_…`). Only a click beside it lets it go back into the island.
- **While the palette is open the island is not drawn,** so no second field stands under the scrim.
- **The island does not float over the lanes.** It has a row of its own under them; the lanes scroll above it. A sheet of thin glass over islands would show them through.
- **`Since` of the new rows is `0.13.0`,** the next version by assumption; who releases corrects it.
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

### Held by no test

- no test: the door `New session with these words` is not offered after a sign of the palette (`>`, `%`, `:`) — the window of the tests has no project folder, so its palette reads no signs; `is_said` is the condition the search of conversations has used since 0.6.1.
- no test: the window cannot be dragged by its head while the palette is open — read from the code, as the review did; the kit's dimming was a drag area, the layer of the palette is not.
- no test: the field of code stops above the foot of the chat (`island::field_beside` passes `foot_of_the_chat`) — the field paints letters on a canvas and a window test sees quads only; `field::no_line_of_code_is_cut_by_the_head_or_the_foot` holds the cut for a foot it is given, nothing holds that the chat gives its own.
- no test: the answer the keyboard went to is followed while the island still grows (`Sight.still_grows`) — the growth cannot be told apart from the scroll in a window test without a clock of frames; that the following ends is held by `composer_blocked::an_enter_that_answered_never_sends_the_draft_too`, which hung while it did not.
- no test: the scrollbar of the island — it is the kit's own.

### For the step that takes the sidebar away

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

### Full check on a Mac (30 December 2026)

`./scripts/check.sh` on `b6c6b6b4b`: fmt, clippy, clippy-driver, smoke and sharp green; 6797 tests passed. Two failures also fail alone on `origin/beta` with the same words (`ade-git` `left_locks::a_lock_of_a_git_that_lives_is_left_to_it`, `ade-ui` `git_servers::a_host_with_a_typing_mistake_is_not_kept_either`); not of this branch. Focused Linux run of the slice: 45 of `command_island::` `palette_comes::` `composer_island::` `question_below::` `question_keys::` `second_chances::` green; `SMOKE_OK`. Stills under `/opt/cursor/artifacts/glass-command-proof/`. Ready to merge; the owner merges.

### Review of the bus and bridge repair (30 December 2026)

Independent review of commit `222b97223` found no required findings. The fix is sound to merge after a green full check. Left optional and can wait: the window still applies its own bus copies a second time (a brief Failed beside a live agent); an older-stamp title, mode or effort change is answered away; `holds_the_bridge` parks both tokio workers and remains a load flake risk for tests.

`origin/beta` with the wrap-up of the backlog is merged in. Linux clippy of `ade-core` free_space needed a platform split for `f_bavail` (already `u64` on Linux, `u32` on macOS).

### The test that was red in the pull request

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

### Known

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

### Words for a reader of Kazakh (Б-12)

`home`: `command` «Іздеу, команда орындау немесе агентке тапсыру». `commands`: `new_session_with_these_words` «Осы сөздермен жаңа сессия». `composer`: `arrows_and_enter` «↑↓ · Enter», the same in the three tongues.

## Design

For `docs/DESIGN.md`, "The look in seven rules":

1. added: the command island of Home is `surface::capsule` with a field in it; the palette is `surface::island(Material::Overlay)` on a layer of its own over the window, and nothing else may lie on that layer.
2. added: the island of Home shows the keyboard with its own hairline in the accent (`theme.ring`), as the island of the message box does.

1. added: in a session the centre has no sheet of the shell; the session asks `surface::rimmed_at(Material::Pane, seam, …)` for the chat and `surface::beneath_a_field(id, lit, cx)` for the message box, and `surface::beneath_what_waits(…, radius::PANE, true, cx)` while a question stands on the box. A view names no fill.
2. added: a field on an island of its own shows the keyboard by the hairline of the island (`composer::edge_of`), never by a second line or a glow.
7. added: the message box keeps the gap of the window from the chat (8, or 4 under 1000); two chats side by side are one sheet with a seam (`surface::Seam`), square at the seam.

Ids for tests and the driver: `island-chat`, `island-composer`, `island-field`; `waiting-card` is the sheet of the island while a question stands on it.

For the section "Glass", sizes. `tokens::island`: `COMMAND` 640, `COMMAND_HIGH` 56, `SETTLES_FROM` 8, `PALETTE_FROM_THE_TOP` 0.1. The palette is round by `radius::PANE`; it was `radius::LG`.

For "Motion": the palette out of the island, `OPENS` 430 on `Edge::shown`, back `LEAVES` 360; in a session `BASE` 160 from 8 above; the scrim `BASE` 160; by a key none. A question out of the message box, `OPENS` 430; the answered one folds in the chat.

Sizes: `tokens::island::CHAT_KEEPS` one third, the share of the middle the chat keeps above a question. Under a card that waits the keyboard in the box is `theme.ring` too, never the ink.

Ids for tests and the driver: `home-command`, `home-command-send`, `palette-scrim`, `palette-tell`, `island-asked`, `composer-answer-keys`.
