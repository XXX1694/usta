# Usta design system

The look is called «Лист», the sheet: a black page, a column of text, and a margin beside it where everything that is not text hangs. This file turns it, and the rules in `docs/VISION.md` → Visual design, into code you can call. Start a new screen here: pick a role, then a component, then a token. A view never invents a colour, a size or a gap.

See every token and component in one window:

```
cargo run -p ade-ui -- --gallery
```

The gallery opens without a store, a bridge or settings, so it is safe to run next to a real Usta. It starts with a table of contents; each section has an id (`ids::gallery_section`), and a click on its name scrolls to it.

## The look in seven rules

1. **Black, not grey.** One ground, `#050505`, under the sidebar, the page, the chat and the panel. Every grey has equal red, green and blue. Nothing brown, olive or blue-grey: a tint of amber or red over black turns muddy, so a tinted ground is never used.
2. **Flat.** Solid fills, 1 px lines, space, type and colour. No shadows, gradients, glows, lit edges, wells or buttons that move. What floats (a menu, a popover, a dialog, a toast) stands out by its lighter ground and its line.
3. **No boxes in the text.** A card surface means one thing: an agent waits for an answer. The code inset is the only other ground inside the chat. Everything else is separated by space or a hairline.
4. **The margin.** Signs, times, counts and who did it hang left of the text, so the text itself starts on one line from the first word to the last.
5. **Turquoise is the agent and the one primary action. Amber waits for you, and nothing else is amber.** What only time can mend does not wait for you: a used-up limit is quiet everywhere until its reset (a grey sign and line, Idle on Home, not counted), and from the reset on it is amber and counted (`TaskSession::waits_for_time`). Red and green only say failed and passed, removed and added.
6. **An icon where a word would repeat.** Roles, actions and states in the margin are icons with their word in a tooltip and an accessible name.
7. **One primary action on a screen**, a solid turquoise block. While there is nothing to commit, the block rests in a quiet grey.

## Where it lives

| File, under `crates/ade-ui/src/` | What it owns |
| - | - |
| `theme.rs` | The palette, written once, and window geometry (`layout`) |
| `tokens.rs` | Spacing, sizes, radii, type, motion; `sheet` (the chat), `leaf` (Home), `press` (buttons), `field` (the living code), `entry` |
| `fill.rs` | Colour roles that the kit has no name for: card, inset, hover, menu row, selected, waiting, idle, added, removed |
| `words.rs` | How an action looks: `word`, `control`, `commit`, `offered`, `opens` |
| `contrast.rs` | Tests: every text and control colour against every surface it sits on |
| `session/sheet.rs` | The chat's page: margin, gap, measure, the turquoise rule |
| `session/entry.rs` | One entry of the feed: sign in the margin, one line of text, how entries join |
| `session/hold.rs`, `session/edge.rs` | The text stands still; the first visible line starts whole |
| `home/leaf.rs` | Home's page: its margin, its rows and the rule that shows progress |
| `role.rs`, `emblem.rs`, `marks.rs` | Which icon a role, an action, a device act and a tool gets |
| `lazy.rs` | A row that is built only when it is near the view |
| `field/` | The living code beside the page |
| `column_head.rs` | The 52 px head of a column: dragging, the traffic lights' room, the sidebar toggle, the counter |
| `segmented.rs`, `choice.rs` | The segmented control and the button that opens a list |
| `key_caps.rs` | A shortcut as key caps, one for every held key |
| `dialogs.rs` | The frame of a form dialog and of every question (`ask`) |
| `focus.rs` | The keyboard's ring and `Walk`: a list that is one Tab stop with arrows inside |
| `signal.rs`, `berkut/` | What a session's mark says in a list; the mark of Usta, at work, at rest, waiting or proud |
| `agent_look.rs` | The sign of one agent among several of the same role |
| `toasts.rs` | The toast column: in-app notices, newest first |
| `session/cards/` | What an agent asks: one frame for a permission, a question and a plan |
| `session/tasks.rs`, `session/queue.rs`, `session/goal_card.rs` | The pinned tasks, the queue, the goal |
| `session/subagent/` | A subagent: its entry, its steps and report |
| `about/`, `release/` | The version of this Usta, what a report says about it, and whether a newer one is out |
| `trouble/`, `session/notice/`, `session/status_line.rs` | What went wrong with an agent: `trouble/words.rs` every sentence, `trouble/acts.rs` which button, `trouble/when.rs` times, `trouble/report.rs` what Copy details takes; `notice/` how it stands above the message box |
| `session/reader.rs` | A long text that scrolls inside its own frame: a request, a plan, a report |
| `page.rs`, `surface.rs`, `widgets.rs` | Page column and titles, rows and card surfaces, small shared pieces |
| `fault/` | What stands in the way of the work outside the chat: `project.rs`, `git.rs`, `worktree.rs`, `storage.rs`, `server.rs` and `devices.rs` hold every sentence, `mend.rs` every button and what it does, `errand.rs` the dialog that runs one command in sight, `face.rs` the notice, `strip.rs` the line at the bottom of the window, `stage.rs` the notice alone in the window |
| `home/welcome/` | The first run: `stage.rs` the one step in the middle, `path.rs` the three places under it and the tick that draws |
| `readiness/` | What is missing and how to mend it, the same on the first screen, in New session and in the chat: `words.rs` every sentence, `mend.rs` the button and the command under it, `step.rs` the terminal that runs it |
| `first_tasks.rs` | The examples of a first task in an empty chat |
| `demo.rs` | The way into the demo and the strip that leaves it |
| `code.rs`, `code/`, `syntax/` | Code blocks and diff lines, their colours, wrapping |
| `glass/` | A live screen: body, drawing, touches, the line under it, the agents' cursors |
| `board/` | The device board: `desk.rs` holds what the engine says, `page.rs` a run going or over, `lanes.rs` and `table.rs` its lanes and steps, `evidence.rs` and `film.rs` what failed, `form.rs` a new run, `words.rs` every sentence |
| `commits/` | The tree of commits: `chronicle.rs` the histories it follows, `drawn.rs` which branches are drawn, `makers.rs` who made a commit, `tree.rs` the view and `keys.rs` its keyboard, `around.rs` the row with my branch, the folded branches and the fades, `live.rs` which part of a line belongs to an agent, `look.rs` lanes and ink, `paint.rs` how lines and signs are painted, `grove.rs` the element that builds only the rows in view, `row.rs` one commit, `reader.rs` the page of a commit, `acts.rs` what can be done with it, `words.rs` every sentence. Reading, order, the choice of branches and lanes are `ade-git/src/history/`, without GPUI. Its place in the sidebar is `sidebar/commits.rs` |
| `drawing/`, `session/figure.rs` | What the agent draws: `plate.rs` one drawing in the chat, `paint.rs` how a figure is painted, `large.rs` the large view, `blocks.rs` Mermaid and SVG in agent text, `export.rs` the picture and the file. The model, the readers and the layout are the crate `ade-draw`, without GPUI |
| `gallery/` | The gallery, one file per group of components |
| `ids/` | Stable element ids for all of the above |

## Colour

| Role | Call | Value | Use |
| - | - | - | - |
| Ground | `theme.background`, `theme.sidebar`, `theme.title_bar` | `#050505` | everything the eye rests on |
| Inset | `fill::inset(cx)` | `#0d0d0d` | a code block, the terminal, key caps |
| Waits | `fill::card(cx)` | `#141414` | the card of an agent that waits, nothing else in the chat |
| Popover | `theme.popover` | `#161616` | menus, the palette, dialogs, toasts, cursor labels |
| Hover | `fill::hover(cx)` | `#1a1a1a` | a row or a word under the pointer |
| Selected | `fill::selected(cx)` | `#222222` | the current row or option, its text in `foreground` |
| Menu row | `fill::menu_row(cx)` | `#262626` | the lit row of a menu; on a popover the hover fill would not be seen |
| Pressed | `fill::pressed(cx)` | `#2a2a2a` | a word or a row held down |
| Hairline | `theme.border` | `#242424` | every 1 px line, written `border_1()`, `border_t_1()` … or `h(layout::HAIRLINE)`, never `border(layout::HAIRLINE)` |
| Field line | `theme.input` | `#656565` | the line under a field, the edge of a toast |
| Switch, off | `theme.switch` | `#757575` | |
| Scrim | `theme.overlay` | black at 65 % | under every dialog, over the whole window |
| Text | `theme.foreground` | `#ededed` | |
| Quiet text | `theme.muted_foreground` | `#9b9b9b` | meta, hints, signs in the margin |
| Control | `fill::control()` | `#c8c8c8` | a live control: Auto, Opus, High, Show all |
| Readout | `fill::idle(cx)` | `#7f7f7f` | a figure, a chevron, a hint, a task that is still to come. Too dim for a lit row: there it turns into `fill::idle_lit` |
| Off | `fill::off()` | `#5a5a5a` | what cannot be used now, without a plate |
| Agent | `theme.primary`, `theme.ring` | `#2ddcc8` | the working agent, progress, focus, the one primary action |
| Waiting | `fill::waiting(cx)` | `#f7b53c` | what waits for the person: the dot, the question in the sidebar, the counter, Answer, the rule of a waiting card |
| Passed, failed | `theme.success`, `theme.danger` | `#5cd67a`, `#ff7a7a` | short words, dots, figures of a diff |
| Added, removed | `fill::added()`, `fill::removed()` | `#00c853`, `#ff2d3d` at 10 % | the ground of a diff line. Both have one weight: the red used to shout |
| Drawn outline | `theme::drawn::EDGE` | `#3d3d3d` | the outline of a node, a lifeline, the base of a chart |
| Series | `theme::drawn::SERIES` | `#17a998`, `#7d86f2`, `#d0609f`, `#3f9be0`, then `#6a6a6a` | the series of a chart, in this order, never by rank. The order passes the colour blindness checks on the page's black; from the fifth series on everything is the one grey. The accent is only for what the drawing calls the one thing that matters |

An agent that shares its role with another working one, or shares a device with it, also gets its own sign: a shape and a colour from its id (`agent_look::sign_of`), one of six shapes in one of four colours. The session's own agent is the turquoise hexagon. Alone, a subagent needs only the icon of its role.

`cargo test -p ade-ui --lib contrast` checks the pairs on every surface they meet: 4.5:1 for text, 3:1 for controls and rings.

Status is never colour alone: a dot comes with a word, or with a tooltip that says it. Selected is always stronger than hovered, by its fill and its brighter text, never by a bar.

## Type

The system font for text, its mono for code and paths, JetBrains Mono in the terminal. `Type` in `tokens.rs`:

| Call | Size / line | Use |
| - | - | - |
| `type_display` | 34 / 42, 600 | the headline of Home |
| `type_heading` | 28 / 36, 600 | a page title |
| `type_chapter` | 20 / 30, 500 | what the person said: it opens a chapter |
| `type_title` | 17 / 24, 600 | a card's question, a session on Home, a section |
| `type_prose` | 16 / 27 | what an agent says |
| `type_living` | 15 / 24 | the message being written |
| `type_running_head` | 14 / 20, 600 | the session's title |
| `type_body` | 14 / 22 | rows, buttons, entries |
| `type_meta` | 13 / 18 | details beside a row |
| `type_note` | 12 / 18, tabular | the margin: times, counts, dates |
| `type_caption` | 12 / 16 | labels of groups |
| `type_code` | 13 / 20, mono | code, diffs, output |

Text of two sizes on one line shares its baseline: `drop_to_baseline(note, text)` moves the smaller one. A paragraph is at most `sheet::MEASURE` 600 wide, about 75 characters.

## The sheet

The chat is one page (`Sheet::of(room)`):

A lane for signs stands left of the text at every size, so everything else has one left edge:

- **Annotated**, from `sheet::ANNOTATED` 620 px: a margin of `MARGIN` 48, a `GAP` of 20, then the text, centred as one block. `sheet.row(note, body)` places both. The header, the tasks, the goal, the feed, the status line and the composer all stand on it, so the text of all of them starts on one line.
- **Plain**, narrower: a lane of `LANE` 34, the text starts at 56, also for the line under a title.
- **Inner**: inside a subagent's block.

In the margin: the time and the 2 px turquoise rule of what the person said, the resting mark of the agent's reply, the icon of a role or an action, "3/5" of the tasks, the target of the goal. Nothing in the margin is a word, except a time or a count.

Space says what belongs together (`Shape::gap_after`): entries of one kind touch, `HALF` 13 between text and entries, 16 after what the person said, 24 around a waiting card. A new prompt opens a chapter: `CHAPTER` 48 of plain space above it. No line divides the turns. A short prompt whose last line would hold one word is shared out over its lines (`prompt::balanced`).

**The text stands still under the reader** (`session/hold.rs`). When a card or a notice comes or goes, when a turn ends or a row leaves, the chat remembers where the topmost visible entry stands, and the last entry keeps at least the height that leaves it there; what is new fills that room first. So the text only ever moves up, by no more than the height of what is new, and that is eased.

While the feed follows its end, its first line is whole: `edge::clean_start` covers a line whose letters the top edge cuts. A feed that the person scrolled is shown as it is.

Home is the same idea at another scale (`home/leaf.rs`): a margin of `leaf::MARGIN` 132 for the state and the project, the page `leaf::PAGE` 912 wide, a row `leaf::HEIGHT` 77 tall that ends in a hairline, and that hairline fills with turquoise up to the share of the tasks that are done. Under `leaf::ANNOTATED` 760 the margin goes and the project stands in the row.

## First run

Until the first chat opens there is one step in the middle of a black window: no sidebar, no living code, nothing to choose between (`home/welcome/`).

- **One step at a time, not a wizard.** Claude Code, then the account, then the project. Nobody presses Next: each step checks itself and goes when it is done. What is there already is never asked for, so a person who has everything sees only Choose a project.
- **The headline is the act** ("Install Claude Code", "Sign in to Claude", "Choose a project"), never the fault. One line under it says what it is and what it takes. Then the button, and only then the exact command, one quiet mono line with a copy icon: it is there to be read, not to be typed.
- **Nothing jumps.** The mark with the name, the headline, the line, the button, the command, the path and See a demo keep their height on every step (`welcome::STEP` and fixed slots). What moves is what happened: the rule of the path fills and its tick draws over `ROOM` 300 ms, the next step comes in over `BASE`.
- **The path** is three lanes of `welcome::LANE` 176 under hairlines, the same filling rule as a session on Home. A lane that is done has a tick, whose room is always kept, and says what was found: "Claude Code 2.1.357", "Claude Pro", the name of the project. It is not pressed and does not look as if it were.
- **A look that is quick says nothing.** "Looking for Claude Code" comes only after 700 ms; a slow shell is named after 10 s, with nothing to press, because Usta keeps asking.
- **What runs, runs in sight.** Install, Update and Sign in open a dialog with a terminal and the same command (`readiness/step.rs`). Its title is what the person does now ("Go on in your browser"), the line under it what happens then, and only under these stands the terminal, with the command below it. It closes by itself when what it was for is there, whatever the program still says. The look that follows says what it looks at ("Checking that it starts…") and has no Cancel, because there is nothing to cancel; when a slow shell makes it longer than 4 s, Close comes. When nothing changed it stays, the reason is on its screen, and Try again is the answer.
- **After the folder** a session with the defaults starts at once, without the New session form, and the keyboard is in the message box. A folder dropped on the window does the same.
- An example of a first task is a row that fills under the pointer and then says "Add to message" before the `+` at its end: it puts its text into the message box and sends nothing. The next example takes the place of the last one; words of the person stay, and the caret stands behind them.
- **The question and its examples stand still.** Their place comes from the height of the window alone (`blank::place_of_the_question`), as if a notice stood above the message box already, so nothing moves when one comes or goes. Where there is no room for both they go as a whole; they never slide under a pointer.
- **The side panel is hidden on a fresh install** (`Layout::fresh`). The person opens it, or it comes by itself once, with Changes, when an agent has changed the first file and the window has room for it beside everything else (`cockpit/side.rs`). Whoever has a kept layout keeps it.
- **A few questions of Claude Code** may come before the first message: how it should look, how to sign in when nobody is, and for every new folder whether it is trusted. Nobody promises a number. The notice says beforehand that they come and that the message can go after them, and "What should Claude do first?" with its examples steps back into quiet ink, so one thing at a time asks. Once the terminal is open, the notice says what is asked and which keys answer it; the words for the first setup fit every step of it, because Usta cannot see which one stands there. Claude Code marks "No, exit" for the folder (2.1.357), so there the words name the arrows first. After a key in that terminal Usta looks at once whether the next question stands there.
- **The demo** is a second window with a strip along its bottom, "This is a demo. Nothing in it is real.", and Close the demo. New session and Add project say there that they belong to the real one.

## The living code

`field/` draws faint code tokens, the sign that a machine works here. It is only where nobody reads: in Home's margins (`beside_page`), in the outer margins of a chat without a panel (`beside_text`) and beside an empty chat (`beside_nothing`), in both only while no side panel is open. Never in the reading column, in the sidebar, in the side panel, under data, or beside the first tasks. It is lit near the pointer, moves only while an agent works or the pointer does, and stands still under Reduce motion.

**No token is cut.** Three strangers of three took "await chisel" at the edge of an empty panel for a fault of the drawing. A token is drawn whole or not at all: it ends inside its zone, it fades and breathes as a whole word (`Zone::ink_of_a_word`), and nothing with a ground of its own ends across it.

## Spacing and size

`space::S0_5` … `space::S12` = 2, 4, 8, 12, 16, 20, 24, 32, 40, 48. Parts of one control sit closer than related controls, groups closer than sections. Heights come from `size`, never from `space`: `ROW_SM` 28, `ROW` 32, `ROW_LG` 36, `ROW_XL` 40, `SUBBAR` 44, `ROW_TWO` 48 (an active session in the sidebar), `HEAD` 52 (the first line of every column). An entry of the feed is `sheet::ENTRY` 26.

Radii: `MD` 5 for rows, buttons and tabs, `LG` 7 for code blocks, cards, menus, toasts, dialogs and the palette. `XL` 12 is the old boxed card that is on its way out.

Controls use the kit's medium size, the default: do not call `.small()` on a `Button`, an `Input` or a segmented `TabBar`.

The sidebar reads from top to bottom: the head, Home / Search / New session in one 32 px row frame, then Pinned, Active and Projects under caption labels, then a foot that never scrolls with Settings and the plan usage ("5h 41%  Week 18%").

- Active holds every session that works, asks something or has failed checks, in the order of the projects. Failed checks of a session at rest also count as Needs you in the counter and on Home (`HomeKey::of` is the one rule); a session that ended is never here. A session whose turn was cut (a crash, a kill, the end of Usta) has ended and still needs the person: it stays in Needs you on Home and in the counter until it goes on or is archived, at most three days, so that old ones do not pile up. A Claude session that was open when Usta closed keeps its place in the sidebar and on Home for the same three days (`CockpitState::is_open`), also a cut one; whoever ends or archives it does not get it back. A session keeps its place when it asks, so ⌘1–9 keep their targets. Its row is `ROW_TWO` tall: the title takes the whole width, the line under it says "project · 3/4 · +52 −4", or the question in amber, or "Checks failed" in red.
- A resting session is one 32 px line under its project: the mark, the title in quiet text and the age. One that is ready for review has a green dot and bright text.
- Ended sessions fold under their project into one quiet line `ROW_SM` tall, "Earlier ›" with the count at the right, on the line of the titles. Unfolded it lists them newest first, eight at a time with "Show more", read from the store only then; "Archived" is the last line of it. A click opens the history.
- A session row in the sidebar and on Home has one menu, on right-click and on the ⋯ that comes over the end of the row under the pointer or while the keyboard is on it: Rename…, Pin / Unpin, then End session for a running one, or Resume and Archive for an ended one, and Delete… last in red. The menu is built only for the row somebody points at.
- A project without sessions is one row and opens its page; groups with sessions keep `S2` around them. The + beside Projects adds one.
- Only one thing is selected at a time: a page, a session or a project.
- Under the list stands Commits with the name of the project the tree is about: the open project, on Home the last one. It is open by itself; folded by hand it stays folded in every project (`commits_hidden` in `layout.json`). A folder without git or without commits is only the folded line, and a click tells why; without a project there is no line. A click folds and unfolds it; folded it is one line and says itself what waits for the server. Open, the sessions and projects get their height first and the tree the rest, at least `commits::LEAST` 160 px and in a window of 640 px at most 40 % (`commits::SMALL_SHARE`). The border can be dragged, a double click gives the usual height back; the height is in `layout.json` too. The border is the hairline that is also above Settings. The list and the tree fade out where they go on (`commits::fade_below`): a row is never cut.

Widths: `SIDEBAR_WIDTH` 264 (216–360) and `PANEL_WIDTH` 480 (320–760), both `fixed` in the kit's resizable row, so a resized window or a revealed panel changes only the session column; the minimum window is 880 × 640.

## Column heads

There is no title strip. Each column starts with a `column_head::column_head` of `HEAD` 52 px, so the sidebar's head, the session header and the panel tabs share one line. The head holds a kit `TitleBar` behind its contents: every empty part moves the window and a double click zooms it, while a press on a control stays with the control. `Rule::Ruled` draws the hairline under the session header and the panel tabs; the sidebar and the pages take `Rule::Open`, and a page fades out under its head (`column_head::fade`).

The traffic lights sit in the leftmost head at 19, 19 (`layout::TRAFFIC_LIGHTS`), with `LIGHTS_ROOM` 86 px kept free (12 in full screen). `column_head::sidebar_row` puts the sidebar toggle after them and the counter at the right edge. When the sidebar is hidden, `column_head::row` gives the centre head the same room, the toggle and the counter.

The counter "N need you" is an amber button with the same number as the headline of Home. It runs `NextNeedsYou` (⌘⇧A): the next session that asks or has failed checks, and only when there is none, the next one ready for review. In a narrow sidebar or session header it shrinks to a bell and the number.

## Adapting to the window

A new or resumed Claude Code session leaves the side panel as the person had it: hidden stays hidden, an open tab stays. The chat is where he works, and the raw terminal beside it would be a second copy of it. Codex and Shell sessions open the terminal, because they live there. Answer in terminal and Show terminal bring it when it is needed. A terminal that Answer in terminal brought is lent: it leaves with the next message that goes in its own session, and the panel is again what it was, hidden or on its tab. While a terminal has the keyboard, or another session is open, it stays for the message after that. It never leaves by itself when the question is answered, because the page would slide under the pointer. A terminal the person opened, or a tab he picked meanwhile, stays.

The window keeps the middle column at least `layout::CENTER_MIN` 440 wide. Which side columns show is decided in one place, `cockpit::fit` (`cockpit/frame.rs`), from the window's width, the measured widths of the sidebar and the panel, and what the person asked for:

- both fit: the sidebar, the middle column and the panel;
- both asked for but they do not fit (under 264 + 440 + 480 = 1184 with the default widths): the column the person opened last stays and the other folds. The panel wins by default, because it holds the work (changes, preview, terminal); opening the sidebar while it is folded keeps the sidebar and folds the panel instead, and opening the panel again swaps back;
- a folded column comes back by itself when the window is wide enough again. A column the person hid stays hidden at any width;
- the panel alone gives way too: it is never wider than the window less `CENTER_MIN`, and its own width comes back with the room (`Shell::widest_panel`).

A maximized terminal belongs to its session and its tab: ⌘L, another session, another panel tab and a new session bring the chat back, and ⌘J and ⌃\` hide it like the panel it is. When one of these two keys hides the terminal that had the keyboard, the message box gets it.

The sidebar is hidden and shown with the ghost button after the traffic lights (`PanelLeftClose` / `PanelLeftOpen`) or ⌘B; the panel with the button at the right of the session header or ⌘J. The tooltips say Hide or Show for what the button does now, whether the column was hidden by the person or folded by the window. A panel revealed for the first time opens at `PANEL_WIDTH`, not at its minimum. The window's place, the two widths, what was hidden, the pins and the folded groups come back after a restart (`layout.json` beside `settings.json`, written after `SAVE_DELAY`); a missing or unreadable value, or a window no screen would show, takes the default.

Inside the session column the composer's measured width (`composer::room`) also drives the header, so one width decides both:

| Room | Composer | Header |
| - | - | - |
| Roomy, from `COMPOSER_ROOMY` 500 | every word, "86k of 200k" | title, place, checks and status with their words |
| Snug, from `COMPOSER_TIGHT` 400 | the share alone: "43%" | the checks keep their word in a tooltip |
| Tight, under 400 | closer words; Compact carries the share; no Goal while Stop shows or a goal is being written | the status is a dot with its word in a tooltip, the mark shows only while the agent works |

The composer takes off its width what else has to fit in its row before it picks a line of the table: Stop, Compact and a mode longer than Auto. Nothing in the row is ever cut off; if words still do not fit, the mode's label ends in an ellipsis and its tooltip says it whole.

The title and the place under it truncate at their end; the header's buttons never shrink. With the sidebar hidden the header counts `layout::CORNER_ROOM` 180 px less room, because the traffic lights, the toggle and the counter move into it.

Height: the pinned tasks are folded to the current and the next one; once the person opens them, their choice holds. Under `layout::SHORT_WINDOW` 760 only the current one stays. A request takes its room from the feed's real height (`Held::fit_beside`), in whole lines, so its title and its answers are in sight together at 880 × 640.

## Motion

Motion says that something came, changed or left. Nothing moves to be noticed, and buttons never move.

| What | How |
| - | - |
| The pointer over a row | the fill fades in over `FAST` 120 ms (`motion::hover_fill`) |
| A new entry | makes room for itself over `BASE` 160 ms, words and cards over `ROOM` 300 ms, the ink of a card a little later. What the person said gets its whole room first and its ink over `FAST` after it, so its large letters are never seen cut in half |
| Subagents that start together | one after another, `STAGGER` 70 ms apart |
| A new reply | its words follow each other by `WORD_STEP` 28 ms, 420 ms in all |
| The end of a subagent | its sign turns over `TURN` 240 ms |
| A picture | develops over `DEVELOP` 420 ms |
| A drawing | nodes fade in one after another within `drawing::NODES` 300 ms, lines draw themselves from start to end over `LINES` 340 ms, 540 ms in all, once; with Reduce motion it is simply there. For these 540 ms it asks for frames of its own, because lines that draw themselves would jump at 25 a second; a finished drawing asks for none |
| The agent at work | its mark moves in one place only: the open session's in its thinking line (`size::MARK` 20), the others in the sidebar. Every other mark is still (`widgets::still_mark`). What it does is seen in the mark (`ade_core::Toil`, read from the activity): it **reads** and its look goes line by line, down and back to the top, it **writes** and the lines are typed from the crown down over a dim head until they join into a whole one, which fades back over half a second and never goes out, it **thinks** or runs something and a wave of light leaves the eye through a grid of dots to the feathers. One round takes `motion::MARK` 2.4 s. Mark, shimmer and living code share one clock of 40 ms (`STEP`), so a second has 25 frames at most |
| The team | motion shows only what happened. What opens or folds follows `team::opened`, a spring at rest after `team::OPENS` 430 ms: half way after 80 ms, soft at the end, never past its place. The edge moves, the words stand in it and come by opacity: `team::WORDS_WAIT` 90 ms later, over `team::WORDS_COME` 170 ms; old words are cut. So a new agent's branch draws itself down the line and its row opens with it. A finished agent first stands for `team::STANDS` 500 ms with its tick, then folds: its row gets lower, and what it came back with stands where its act was. A message and a report run the line as one 6 px dot in `team::TRAVEL` 600 ms, then the row of whoever got it lights once and goes out over `team::LIGHTS` 500 ms. The act of an agent shimmers only while it really runs, on the beat of the chat's mark (`pulse::in_time`), so an open team asks for no frame the chat does not draw anyway. The bars grow once a second. A team at rest asks for none. A replay asks for frames only while it plays and has no shimmer. Under Reduce motion nothing moves, and a replay goes from event to event, `team::STILL_STEP` 900 ms each |
| The end of a turn | the eye of the mark in the header lights up once, over `PRIDE` 1.4 s, and stays lit while the session is ready for review |

A tooltip comes only after the pointer moved onto its button (`hints.rs`), and on the first screens a word or a row lights up only after the pointer moved since they came (`hints::Stirred`, `Words::word_once_moved`). A button that appears under a resting pointer says nothing by itself, and a tooltip never covers the sentence it belongs to.

**Reduce motion** leaves only changes of state: no shimmer, no moving mark, no pouring; the verb reads "Working…" and the window asks for no frame at all.

## Icons

One outline set, Lucide from the kit: `row_icon` 16 in rows and in the margin, `inline_icon` 14 inside text; quiet by default, full contrast on hover or selection. Every icon that stands for a word is an `emblem`: it has the word as its accessible name and in its tooltip.

- **Roles** (`Role::of(name).icon()`): a planner or orchestrator Route, an implementer Hammer, a reviewer Glasses, a tester FlaskConical, an explorer or researcher Compass, a designer Palette, a writer of docs BookOpen, security Shield, data Database, release and build Package, anyone else Bot. The words that lead to a role are one table in `role.rs`, with a test.
- **Actions** (`marks::tool_icon`, `emblem::deed_icon`): read FileText, edit Pencil, search Search, a command SquareTerminal, git GitBranch, a check ClipboardCheck, a question MessageCircleQuestion. Several joined into one entry take the most telling one: an edit before a command before a read.
- **Acts on a device** (`emblem::device_icon`): power, open, read the screen, tap, type, swipe, picture, and the flag, tick and cross of a verification.
- **The agent** is Usta's own mark, the head of an eagle (`berkut`): turquoise at work, amber when it waits for the person, dim with a lit eye when its work is ready, grey at rest. `widgets::toiling_mark` in the thinking line, `widgets::list_mark` through `signal::mark` in lists, `widgets::still_mark` where it must not move, `widgets::brand_mark` for the logo. A Shell session shows `SHELL_ICON`. Never `Sparkle` or `Sparkles`.
- A project shows its stack as the brand's own colour logo, the one exception to "one outline icon set": `brands::stack_mark` without a tile, 16 px in the sidebar and in a project row on Home and 14 px before a project's name in a session row, a `LOGO` 28 px mark in the margin beside a project's title (`ICON_SM` before its path when there is no margin), the same 16 px mark in the palette and in the project list of the New session dialog; `brands::command_icon` is the single-colour silhouette for a place that takes only a mono `Icon`. Every file is trimmed to its mark, so a logo fills the slot by its larger side; wide wordmarks stay short. The files come from devicon (MIT) and simple-icons (CC0) (`assets/brands/NOTICE.md`); logos that vanish on the dark canvas are recoloured there. A composite stack shows its client first, then the web framework, the server framework, the language; two parts of one kind keep the order of the stack. A project without a stack keeps the outline folder.

## Components

| Need | Use |
| - | - |
| An action | `Words` on the kit's `Button`: `commit(disabled, cx)` for the one primary action, a solid turquoise block, or dim words without a plate while there is nothing to commit; `offered(ink, cx)` for an answer, a neutral block, amber words on Home where it waits for the person; `control(cx)` for a live control of the composer; `word(ink, cx)` for everything else, a word with room around it; `at_rest(cx)` looks off but stays enabled. Red words destroy. The kit's outline, warning and secondary are not used |
| A word that opens a list | `.opens(cx)`: a quiet chevron close after the word. It must be seen without the pointer |
| An action without a label | `Button::new(id).ghost().icon(..).tooltip(..)` |
| An action that cannot run | `.idle(cx, disabled)` from `widgets::Idle`: text in `fill::off`, no plate, and the tooltip says why. Never `.disabled(..)` alone |
| Order of answers | one row, the primary first at the left edge of the text, all of them recognisable as buttons. What an answer changes for longer stands under its own button and begins with that button's name. Tab follows the same order |
| A meant answer | every way to answer a card goes through `SessionView::reply_if_meant` (`cards/rest.rs`). A card takes an answer when it has stood still for `motion::REST` 300 ms, and its answers light up in that time. A click counts when it was pressed on the resting card, did not bring the window forward, and belongs to a series that began on this card; otherwise it only chooses |
| After an answer from the keyboard | the focus goes back to the composer, and that Enter is spent: held, or pressed again within `motion::REST`, it sends nothing until it was let go (`cards/spent.rs`) |
| An answered card | one line: what was asked, then the decision as a word (Allowed, Always allowed, Denied, Approved), never the sign alone |
| Who asks | the sign of the role in the lane at every width; its kind and the whole task in the accessible name of the card and in the tooltip of the task |
| A step that runs | no row at first: the status line says it. After `motion::LONG_STEP` 5 s, or while a card waits, it gets its row and keeps it |
| Clocks in the chat | one tick a second (`session/clock.rs`), only while a subagent works beside a waiting card or a step is about to get its row; nothing ticks at rest |
| What moves without end | everything takes one tick, `pulse::in_time(period, draw)`: one timer for the window every `motion::STEP` 40 ms, however many marks and lines move, so ten agents draw no more frames than one. A period is a whole number of steps. The background has no tick of its own (`pulse::go_along`), it is drawn when something else moves. Nothing wakes the window when nobody works or under Reduce motion (`tests/one_tick.rs`). Never `with_animation` for something that repeats |
| An entry of the feed | `entry::line`: `sheet::ENTRY` tall, the sign of its kind in the lane, a label, the target in mono, a quiet note. The hover fill reaches `S2` past the text on both sides. Steps in a row join: "Ran 2 commands, read 7 files", with "1 failed" in red. A step that still runs is only in the thinking line and comes into the feed when it is done |
| What the person said | `type_chapter` behind the turquoise rule, the time in the margin. Over 180 characters it is set as prose. Over 14 rows it shows the first 11 and "Show all 301 lines"; over 60 rows it opens in a page of half the window that scrolls inside itself |
| What the agent said | `type_prose`, the resting mark in the margin once per reply. A new reply pours in word by word (`motion::WORDS`), the first time only: the whole of it is laid out in its first frame and only the ink comes later, and it is finished at once when the next reply speaks. Cells of a table are 15 / 22 and begin at the top of their row, so the first lines of a row share a baseline |
| Rows that arrive | a row opens and its ink follows, at most three plain rows at a time; subagents come one after another, a card always opens. When more arrive together they are simply there (`session/arrivals.rs`) |
| A subagent | one entry: the icon of its role in the lane (with its own sign before it when another of the same role works, or shares its device), the task, "4 steps", a still mark while it works, the time that ticks. Under it one quiet line: what it does now, "Waits for your answer" in amber, or the first sentence of its report. **It keeps both lines until the turn ends**, then folds to one. A click unfolds its steps and the report. A launch that returned at once is not an end: only a report, a failed launch or an error is. One that never reported reads "Ended without a report" once the session rests |
| Pinned tasks | `tasks::checklist`: "3/5" in the lane, the current task, the next one, and "2 more". A click on the count opens all of them, one a line, the tick first (`steps::list`). What the agent does now is in the thinking line only |
| Task steps on Home | the same `steps::list`, unfolded inside the row by a click on "3/5" |
| The status line | a `ROW` above the composer that keeps its room when it is empty, so the composer never moves. The mark at work in the margin, the verb, the clock, the activity. While only subagents work it says that instead of a verb. "Claude Code is starting" and, after 8 s without a sign of life, "still starting" with the seconds, take the same place, with the mark at work beside them, and so do Session ended with Resume and the notice below. While the feed is scrolled away from its end, "Latest" stands at the end of this line: nothing floats over the text |
| What an agent asks | `session/cards`: one frame for a permission, a question and a plan: the waiting ground from the lane to past the measure, and an amber rule beside it. The title says the wish in plain words ("Claude Code wants to run a command"), the subagent's task or the path under it, one amber line per warning, then the request. **Nobody approves what he cannot see:** while a card waits the composer folds to its field and the card takes all the height the feed has (`Held::fit_beside`, from its own measured size). What still does not fit ends with a whole line, a hairline and "Show all 19 lines", which opens the whole text. Then the answers, and under them the field whose words go back with a denial. A cut request says how many characters are not shown and offers Show in terminal. Control and bidirectional characters are spelled out (`ade_core::revealed`), never drawn. They are one Tab stop: arrows walk and choose, a number chooses, Enter on a chosen option sends it. ⌘⇧A scrolls to the card and puts the keyboard on it, the next press goes to the next card of the session; after an answer the keyboard is back in the message box. A request nobody answered for an hour goes to Claude Code's own dialog: its card keeps the request, loses the field and the answers, says "Moved to the terminal" and offers Answer in terminal; a question does the same. An answered card is one row of the feed; the card of a subagent waits in the main flow and, once answered, goes among the steps of its block |
| An answered card | one entry: the plan's or the command's own words in `foreground`, then "approved", "allowed", "denied". A command that was allowed once and stands right above as its own entry says nothing more |
| The composer | a line on the sheet, not a box: `input` at rest, turquoise while it has the keyboard. Under the text `+`, the permission mode, the model and the effort as live controls, then the context, Goal, and one place at the end: a square Stop while the agent works and the field is empty, Send from the first letter. While a card waits only the field stays, so a note can still be written. The glyph of `+` stands under the first letter; menus open upwards |
| Context | `usage::context`: "Context 43%" in one form at every size, "86k of 200k tokens" in a tooltip. From 70 % it turns bright and Compact stands before it; in the narrowest composer a click on it compacts |
| The effort | a word in the composer; its popover keeps the level, five stops on a turquoise track, Low and Max. A click or a released drag applies at once (`/effort <level>`); ← → Home End preview and "Enter applies" stands beside the level; Enter applies; closing without Enter keeps the applied level. The level is the session's own (`TaskSession.effort`): set when the session starts, changed here or by what Claude Code reports, kept after a restart. A level Usta has not seen opens with no stop chosen: "Not known" as the title, no thumb, nothing lit, and Enter sends nothing; the arrows start from Medium. A model without `xhigh` (Opus 4.6, Sonnet 4.6) gets four stops and four notches (`slash::Scale`) |
| The command list | typing a bare `/word` opens it above the composer, as wide as the composer: popover ground, hairline, `LG`; rows `ROW_LG` with the icon, the name and the `/text` in mono; the chosen row in `fill::menu_row`; Clear last behind a hairline in red. ↑ ↓ choose, Tab runs the chosen row; Enter runs it only when the text starts a command name or a row was chosen with the arrows, otherwise Enter sends the text as written (`/context` never becomes `/compact`); Escape closes and keeps the text; Goal enters goal mode, Effort opens the slider, Clear asks first |
| The + menu | the same lines through one function (`controls::menu_line`): Mention files… `@`, the commands, Clear the conversation |
| What went wrong | `session/notice`, one component for every failure of an agent and for every question it asks only in its terminal. **One place:** above the message box, where the person looks, whether the chat is empty or not; the row of the feed that says the same is hidden until the notice goes. **Parts:** a sign in the lane, a headline (`type_living`, medium), one sentence what to do, then the answers in one row: one solid button that repairs it or leads to where it is repaired (when the button runs a command, the command stands above it, the same quiet line as on the first screen), at most one other way as a word, Details. Details unfold the words of Claude Code and the code on the inset, with Copy details, which leaves out paths, names, addresses and whatever looks like a key; only "did not start" is unfolded by itself, because its reason stands nowhere else. **Colour:** the sign is amber while the person is waited for, quiet while only time helps (a limit of the plan before its reset). A limit of one model waits for you at once, because another model helps. A button that has to wait rests (`at_rest`) and lights up when its time has come. Once something is written, Send is the one solid button and the notice's turns neutral. When the message has to wait for something in the terminal it is the other way round: the way there is the solid one, at rest while that terminal has the keyboard, and Send is a word. Never two solid buttons. **It goes by itself** when the cause is gone: the time has come, the connection is back, the account is signed in, the model changed, the conversation compacted. A turn that was cut then says what passed and offers Continue. A countdown ticks in whole minutes, so a resting window wakes once a minute |
| What stands in the way | `fault::Notice`, the same parts, words and colours as "What went wrong", for everything that is not an agent: a folder, git, the history, the settings, a server, a device. It stands in the one place the thing belongs to: the page of the project, the footer of Changes, Preview, New session. The lists carry only its sign in the place of the logo (`sign_in_a_list`), bright and never amber, because no agent waits there, and Home says the headline and Repair. **New session shows one at a time:** a missing Claude Code or account, then the project. **What Usta notices by itself** it looks at every 3 s while something is wrong and the window can be seen (`sight::returns`: a hidden window sleeps), and once when a page opens or the window comes back. **A question in a dialog** is used when the person has just done the thing (added his home folder) |
| A command that a button runs | The whole command stands beside its button, wrapped, never cut, also the one of an installer or of a sign-in. One component shows it everywhere, `readiness::mend::shown`; in a `Fault` it comes with the button by itself (`Mend::line`), and a test holds that no button runs what is not shown. The press approves exactly this text and nothing that was not shown. A command that came with the project's own files has no such button, it waits for an approval on the project page. What needs a password or takes long runs in a dialog with a terminal (`fault::Errand`), which closes by itself when what it was for is there |
| The line at the bottom | `fault::strip`: only for what concerns the whole app (the disk is full, the settings have a mistake, Usta runs from its disk image). One line of `HEAD` under a hairline: the sign, the headline, the advice cut with its tooltip, one neutral button. One at a time, the worst first. What only informs has a cross; what loses the person's words has none and goes when it is over |
| The history does not open | `fault::alone`: the notice alone in a black window, like a step of the first run, because without the history there is nothing else to show. Nothing is deleted: the old file is kept beside the new one under its day, and a note says its name |
| The empty chat | an untouched Claude session asks "What should Claude do first?" with first tasks that fit the project under it (`first_tasks::examples`), and the message box has the keyboard. Nothing else stands there: what is wrong stands in the notice. A queued first message takes the question away |
| A newer Usta | `release/`: one quiet row at the foot of the sidebar, "New version", never amber and never a toast. A click opens the download page and the row goes until the next release; Settings → Usta keeps it. The address is Usta's own, nothing from the answer is opened. Only an installed app asks, once a day, off the main thread, silent without a connection |
| About and Report a problem | one dialog (`about/`, `dialogs::tell_with_another_way`): the version as the title, the whole text that will be copied on the inset, then Copy and open GitHub, Copy details. A test holds that no path, name, code or key is in it |
| The plan's limits | "5h 41%  Week 18%" at the foot of the sidebar, the resets in the tooltip. From 80 % a limit gets a line of its own in amber with its time: "5h 93%, resets 15:45". At 100 % it is quiet again: only time helps, and the chat it stopped says when |
| The queue | quiet lines above the status line under "Queued", each with an X; after a Stop with Send now. Enter always takes the words: while the agent starts, is signed out, waits for a limit or has ended they wait here, and the caption says for what ("goes when Claude Code is ready"). A session that ended without trouble is resumed by the message itself; after a crash or a cut the notice decides, because Continue picks up the old work first. Nothing is ever typed into a terminal that may show a question: not Enter, not Shift-Tab, not a command, and ⌘Enter and Send now are no way around it (`Cockpit::send_block_for` is the one gate). After a message that nobody took, Send again comes only once the person has seen the terminal. The draft and the queue come back with their session after a restart. When they go is in the tooltip of the caption. No box and no icon. Send has a tooltip only when something is written and would wait: "It goes when the agent finishes. ⌘Enter sends it at once". While the agent works Enter queues and ⌘Enter sends at once; the next only after the agent has worked again or 3 s have passed; the goal card notices a queued `/goal` or `/clear` as it goes |
| A question's options | full rows with a hairline between them, the hover fill, the number of the key at the right end; buttons to a screen reader. A click answers; arrows or a number choose, a turquoise tick shows it, Enter sends |
| A check | a green tick or a red cross in the lane and beside the title, the same sign at every size (`status::gate_sign`), then "tests failed" with the last line of the output |
| Earlier prompts | ↑ in an empty composer brings back the previous prompt of the session, more ↑ goes further back, ↓ comes forward and ends on an empty box. Editing the text or moving the cursor gives the arrows back to the text; the command list keeps them while it is open |
| Goal mode | the composer's line stays turquoise, a strip over the field with the target, "Goal" and Cancel; Send becomes Start goal, at rest until something is written and over 4,000 characters. Escape, Cancel or Goal again leave it |
| An active goal | one entry under the tasks: the target in turquoise in the margin, the condition in two lines at most, how long it has run, Status (`/goal`) and Stop goal (`/goal clear`), a hairline under it |
| Home | the headline answers "does anything need me" in one sentence, bright for what does and quiet for the rest ("Two need you. Three working, one ready."), then New session and All / Waiting (without a summed number: the sentence counts apart). Sections Needs you, Working, Ready for review, Idle, Projects; the section's name stands in the margin of its first row only. A row: the title and the action or age, then what happens now, the tasks and the figures in a lane of `LANE_DIFF`, so tasks end on one line. A row is built only near the view (`lazy`) |
| Nothing to show | `widgets::empty_state(title, action, cx)`: one short quiet line, and at most one button. No second sentence. An empty chat says one sentence in the middle, with living code on both sides |
| A choice between two to four views | `segmented::segmented(id, segments, selected, pick, cx)`: words on the ground, the chosen one bright over a 1 px line; a `Segment` may carry a count. `segmented_lane` fills the lane of a form, and `Segment::missing(Some(why))` turns a choice off and says why beside its name. It keeps the kit's tab roles and arrow keys |
| The team at work | `team::TeamView`: one list, a line an agent. On the left the grey line of who called whom, only the last bend takes the colour of the state; then the icon of the role, the name in full ink (the task, the same words as in the chat), what it does in quiet ink, the time and one mark of the state: a ring works, a dashed ring waits for its own, an amber dot waits for the person, a tick is done, a red cross failed, a quiet dash was stopped by the person or ended without a report: neither is a failure. What it does is shown whole, or by as many of the first words of a command as fit, two at least, or not at all: never a stump. Under every name a bar, all on one scale from the prompt to now: turquoise works, turquoise at a third waits for its own, amber waited for the person and stays, a red tick failed and stays, grey came back. No ruler and no upright lines, except the playhead of a replay. A question and a failure are told whole under the name, with who acts next. More than eight agents, or a low window: rows of 28 px, then the finished ones of one parent fold into "2 done", then the list ends with "4 more", never with a cut row. The signs of `agent_look` stand only where two could be taken for one another: they changed one file, drive a device, or share a name. Under the list the last message, once, and only when the list does not say it already. No sum of tokens: what Claude Code tells of an agent is the size of its last request, on the page of the agent called context. Allow stands in the column only for a command that is shown to its end and has stood still, otherwise only the way to the chat |
| A list row | `surface::list_row(id, selected, window, cx)`: `ROW` 32, `S3` sides, `S2` gap, `MD`, the selected fill or the hover fill fading over `motion::FAST` |
| A status | `status_chip`, `gate_chip`; a bare dot only with a tooltip that says the word. A working session shows one signal, its mark at work |
| A code block | `code::code_block`: the inset ground, no line around it, `LG`, the language at the top right |
| A diff | `code::code_block` with `detail::diff_lines` in the feed and in requests, `code::diff_cell` in the panel: the same look everywhere. One number column that never runs backwards (`Numbering`): the number of the new line, none on a removed line; a deleted file counts its old lines. It is as wide as the longest number of the file, the sign in a lane of its own (`size::SIGN`), the 2 px stripe at the very edge and the 10 % tint across the row. Side by side, each half has its own number. A long line wraps between words and every further row hangs two columns right of its own start, never left of it; a word breaks only when it does not fit beside that indent, after its punctuation first (`code/wrap.rs`). A hunk is one quiet `ROW_SM` line in the UI font: the function it is in, else "11 unchanged lines", "New file", "Deleted file", and never the raw `@@` |
| A live screen | `glass::Screen`, one entity per device or page. The body is flat: the bezel in the ground's black, one outline, the island, notch, hole or home button, side buttons as plain marks. Its proportions come from the device's own files when the source knows them, otherwise from one table (`glass/table.rs`) as shares of the short side of the screen; an unknown model gets a plain body with its real aspect, a page only the outline. The outline is the accent, 2 px, while the keyboard goes to the screen, and the line under it says "Keys go here, Esc leaves". That line (`ROW`, meta) holds a dot with one word (Starting, Live, Still, Lost, Closed), the source when it is not the best one with the reason in its tooltip, then the buttons the device has: Home, Lock, Back, Recents, Turn; with three screens or more they fold into ⋯. A touch is a plain white dot (`fill::finger`, 22 px) that goes over `motion::FAST` after the lift; with Option held two dots mirror each other, with Shift too they move together. A lost or closed screen keeps its last picture under a card with the reason, and Restart when it does not come back by itself |
| The device board | A page of its own in the middle column, `board::BoardPage`. The headline is the result ("Add an expense, 5 of 6 lanes passed"); under it a run that goes says its queue ("3 at once, 3 wait", the limit and every reason in the tooltip), a run that is over its conclusion. One grid from top to bottom (`board::measure::Grid`): the steps on the left, a column per lane (`tokens::board::LANE` 136 to 188), so two lanes leave the room to the words and six stand side by side in a 1440 window. More lanes scroll sideways, all rows as one, and the steps stay. A lane is a name, its variant in words, the live screen without the line under it and without words at the cursor, and one sentence on what it does; a finished lane keeps its last picture, a waiting one shows the empty body of its device. The steps stand once, with a mark per lane: embers at work, a quiet tick, a dash for not reached. **Only the row where lanes part is bright**: ✕ Failed in red, ≠ Differs in white, the reason under the step; the same difference is told once, at the first step. A click on a step opens what each lane saw, how long it took and its still |
| The report of a run | the same page when it is over: the conclusion, then What failed (the still in the body of its device, Play runs the seconds before in the same place and ends on the still), Differences, all steps, Earlier runs. Add to message is the one primary action when something failed: it puts the conclusion and the path into the message field and sends nothing |
| A new run | `board::StartForm` on the leaf of Home: Scenario, Devices, Variants (one line each, what is set is bright), one hidden field per secret, then Run on N lanes with how many go at once. What cannot start says what it lacks beside the button. A device that is off says that it is started for the run and shut down again. Secrets live in the field only and are gone when the run begins or the page is left |
| A run in the chat | one entry under the sign of the board: what runs, how it stands now, Open the board. It never joins its neighbours |
| A drawing | `drawing::Plate`, a figure in the text column: no frame, no box, the caption under it with the title bright and one sentence quiet. The agent says what is connected with what, `ade-draw` lays it out for the width of the column, in steps of 20 px from 320 to 600, and Usta paints it, so it is sharp at any size. **Nodes** are outlines on the ground with their sign (service, database, queue, file, person, device, outside, code), the name in 14 medium, one note under it. **Groups** are the inset ground with their name at the top left, no line. **Lines** run straight or bend once with a 7 px corner; lines that leave one node share a trunk, lines that come to one node share an arrowhead; a label stands in a gap of its own line and never on another. One node or one path may be turquoise. The pointer on a node or a line leaves it and its neighbours bright, the rest steps back to 26 %. A node with a path opens its file: in Changes when it is changed, else in the editor of its kind, never something that runs. A click elsewhere opens the large view; ⋯ at the end of the caption, under the pointer, has Open large, Copy as picture and Save as SVG. A drawing with the same id changes in its place, and one entry "Drawing changed" leads to it |
| A chart | the same figure. Hairline grid, ticks only where values are not written on the marks, one axis, days as people say them ("Dec 12", "12 дек"). A single line is turquoise with its last value at its end; several lines carry their names at their ends; bars are 24 px at most with a rounded end, lie down when their names are long, and carry their value when there are few. Parts of a whole are one bar of 28 px with its list under it, never a pie; more than five parts become ranked bars. A goal is a dashed line with its name. Under the pointer the value stands beside it |
| An illustration | the agent's own SVG, cleaned (`ade_draw::picture`): shapes, text and gradients stay, scripts, images, links, filters and animations go, and the agent is told what went |
| A Mermaid or SVG block in agent text | the same `Plate` in the text, once its fence is closed. What the reader does not know stays a code block with one quiet line that says why |
| The large view | `drawing::open_large`: a dialog as large as the window on the page's own black. The wheel or a pinch zooms at the pointer, two fingers or a drag move, `+` `−` `0` and the arrows do the same, the percentage fits it again, Esc closes |
| Who has the screen | in the line under every live screen: Live or Still, then the agent that acts, its sign and the icon of its role, or a white dot with You. Beside it Take over, and Give back while the person has it. A touch, a key, the wheel or a button of the device takes the screen by itself for 6 s of quiet, Take over for 60 s. The agent's acts wait up to 4 s in that time ("You, the agent waits") and are then refused in words; reading the screen stays allowed |
| An agent's cursor | `glass::Cursors`, an overlay entity under the person's dots, one arrow per agent in its colour with a 1.5 px edge in the canvas colour. It bends slightly on its way (120 to 260 ms by distance, at most 50 ms more once the answer is there), frames the element (2 px, 3 px outside it, gone when the act lands or the screen under it changes), presses with one ring, draws a swipe as a line with a head, types letter by letter in its label. The label is a popover chip with the sign and at most five words, "Tap Sign in" and then "Tapped Sign in"; it stays inside the picture, clear of the element and of other labels, green with a tick after a passed check, red with a cross after a failed check or act, then with the reason. After the words the cursor rests with its sign alone and leaves after 6 s. Flat: no glow, no shadow. Reduce motion: it is simply there. **At speed** (acts less than 900 ms apart, a list of steps): while the screen settles it already walks to the next place, 100 ms at most, so it stands there when the press comes; the words appear whole instead of letter by letter, one label at a time; the last three places stay as small dots joined by a hairline, each fainter than the one after it, and go 1.2 s after the last press. Single presses leave no trail. It asks for frames only while something moves |
| Verification | under the screen, behind a hairline: the steps on the device that is shown, each an icon of its act and the act in words ("Opened Settings", "Tapped Wait"), never an id or a package name; a check bright with a green tick or a red cross; pictures develop from grey (`motion::DEVELOP`) |
| Where the agent is | The Preview goes with the agent (`cockpit/whereabouts.rs`): it shows the device he acts on. A tab that the person picks stays until his next message. Nothing jumps: calls side by side and two agents at once leave the picture where it is. A tab that is not shown and on which an agent works wears his small sign, and then the shown one does too |
| The tree of commits | One margin of lines, one column of words (`commits/`). **Where I am** is the first row and never scrolls: a ring with a dot, my branch, its arrows. My branch is that of the open session, without one the branch checked out in the folder of the project. A click leads to its newest commit, which has the same ring; that commit does not say the name again. **An arrow** speaks of the server only: ↑ to push, ↓ to pull, on every branch with a copy there; what is not merged yet is said in Changes. The copy is the branch of the same name, or the one it follows unless that is somebody else's (a worktree that began at `origin/main` has none). **Which branches** (`ade_git::View`): mine, the one checked out and its copy, those of the agents, first the ones at work, those with a commit of the last 24 hours that nothing drawn holds already, four open lines at most; when none of these has a commit, the branch of the project; a branch just made in the tree has its name there; the rest is one row under the tree, "4 more branches", that brings all of them and folds them again. It is a choice of branches and never of commits: both views are compared with `git log --graph --date-order` of the same branches. **Order** is git's own: what came last is on top and nothing below it moves when a commit comes. **Lanes**: the first one is mine, agents stand next to it; every branch keeps its lane from its tip to where it left; the lanes are laid anew only when a branch is born or others are chosen. Four lanes 12 px apart are drawn. Where more lines run at once, because several branches were merged in one time, they share the fourth, and it is a grey band there: a band means several lines. A line turns once, a corner of 6 px in the row of its commit, and leaves a gap where it passes under another. **One left edge** for all words, after the lanes the tree has or will have when the agents commit; only with all branches and more than four lanes the words follow the lines. **Ink**: my line is bright, and while no session is open, as on Home, it and its words step back, others take one of three quiet hues of `theme::drawn::SERIES`, neighbours never the same, and keep it when lanes move. A commit is turquoise, with its line down to the one before it, only when a session of Usta is proven to have made it (`commits/makers.rs`) and an agent has a session open on that branch; full on my branch and half on the others. A commit of a person never is. The pointer on a session in the list lights its line. Amber is never here. **A sign** is a full dot when the commit is on the server too, hollow when it is only on this Mac, pale when only the server has it, small for a merge; of a commit that only a tag holds nothing is said about the server. The eagle sits once for an agent, on the newest commit it made on the branch it works on, and only while it works; on the commit where I am it sits in the ring. Every sign says in its tooltip what it means. **The words**: the kind (`feat(ui):`) only where there is room for it (`commits::ROOMY`), a merge is "Merge first-day" and not where to. **A time** is said once for all the commits it holds for (now, this hour, 3h, 2d, 12 Dec); the pointer brings it for any row. A tip has a second line with its names: worktrees, branches, tags. The author and the whole subject are in the tooltip. Under the last row stands why a history does not go on: older commits are not on this Mac (a shallow copy), are not shown (more than 200,000) or cannot be read |
| A new commit | comes in as one, sign and words together, on top of rows that glide down with it over `ROOM` 300 ms; nothing jumps sideways. More than five at once, a history that was rewritten, another choice of branches and a tree that is scrolled away change without motion, and what was in sight stays in sight |
| A commit | `commits::Reader`: the words, who and when, the session that made it, then its files in the look of Changes, only to read: no Stage, no Discard, no Viewed. Icons in its head copy the hash, open it on GitHub (only when it is there), make a branch or a session from it. It takes the place of the side panel; when three columns do not fit, it takes the middle and the tree stays. Nothing in the tree or here moves a branch or a file |
| A notification | `toasts::push(Toast::info / warning / error(..))`: a column at the top centre of the middle column, `S2` under its head, with `S2` between cards, newest first, three at most, so it never covers the panel or the header's buttons. A note about a session is not toasted on Home or while the sidebar is in sight, because its row and the counter already say it. `LG`, popover ground, a hairline; the tone's icon on the title's line, the title in body 500, the message in meta (body when there is no title), a close button. Info leaves by itself after 6 s, a note about a session (`about_session`) after 10 s, since the sidebar and the counter still say it; an error stays until closed. A failure that would otherwise only reach the log (hooks not installed or removed, history not read, a touch lost on the way to the device) is an error toast that says what to do, with a key so it never piles up; the same touch failure is said once. A toast about a session goes when that session is opened, no longer waits or leaves Usta, and an open session gets none (`toasts::of_session` is its key). Whatever floats keeps the click it gets: a toast, the jump button and a pinned head take `block_mouse_except_scroll`, so the wheel still scrolls the feed; the command list and an open context menu take `occlude`. OS notices still go through the kit with `NotificationDelivery::System` |
| The git note | what a git action said, above the footer, in meta with a close button. What only tells goes after 10 s; a failure and an Undo stay. After a discard or a hunk revert it also has Undo as a word, which puts the text and its staging back; if the file changed since, nothing is touched and a toast says where the old text is kept |
| The person's pages | Settings, the project page, dialogs, the palette, Changes, the terminal and the refusal window stand on the leaf of Home; their parts live in `page.rs`, `folio.rs` and `dialogs.rs` |
| A dialog | `dialogs::form` for a form (`DIALOG_WIDTH` 520) and `dialogs::ask(Question { .. }, window, cx, answered)` for a question (`ALERT_WIDTH` 420): popover surface, `LG`, no X. The answer is the one solid button at the left edge of the text, a red tint when it destroys; Cancel is a word at the end of the line (`folio::parted`). The title names the decision, the button names the result ("Discard changes", "Quit Usta"). `dialogs::ask_for_name` is the same question with a field, for a new name. A question opens with the focus on its answer (or in its field), so the ring shows what Enter does, and Enter on Cancel cancels. While a dialog is open, the window's own keys wait (`shortcuts::on`). A dialog with a form sets `on_ok`, because Enter anywhere in it but on a list button (which opens its list) or a segment is Confirm; the button that commits has the focus when the dialog opens. While its work runs, `on_cancel` returns false, so it cannot be left halfway |
| A page | `page::opening`, then `page::section(leaf, title, rows, cx)`: the name of a section in the margin, one column of rows (`page::setting`, `page::entry`) with a hairline under each, the control at the right end. A setting is one line of `ROW_TWO`; its `page::Aside` holds a tooltip and, only where one would regret not knowing, a line of at most six words under the name. Under 760 px the names go above. A field is a line to write on (`folio::blank`), its label in the margin (`page::field`); the line is turquoise while it has the keyboard |
| The project page | the logo in the margin, the name, the path under the home folder as `~` cut in its middle, then Run (in the latest session of the project) and New session at the end of the title. One solid button at a time: New session is a word while the open tab has its own step (Approve, Save, Import). Commands and checks that wait for an approval have the amber rule (`folio::slip`); approved checks are one line with Turn off |
| The New session dialog | the page in small: labels in a margin of `measure::LABEL` 84, one row for each choice (`folio::labelled`): Project, Runs in where the project is a repository with a commit, with Branch and Setup under it for a new worktree (a free branch, `task/dec-24`, stands there as a hint and is taken when nobody writes another; each project opens with the place its last session was started in), then the agent and its choices as one line ("Claude Code · Opus · High · Auto") that unfolds into Agent, Model, Effort, Permissions and Orchestrator and stays as it was left. What is missing stands under them with its own button (`readiness/mend.rs`); that button is then the primary one and Start reads Start anyway, or rests when there is no Claude Code to start. On a project page the dialog opens with that project |
| The Changes tab | files edge to edge on the ground. The head of a file is `ROW_XL`: the name whole in body 500, the folder after it in meta and cut from its start, `staged` in meta, the figures, a box for Viewed (its name is in the tooltip), then ⋯ with Stage and Discard changes…. A name longer than its room is cut in the middle, and the tooltip has the whole path. The head of the file being read stays pinned to the top. A file marked Viewed folds and goes quiet. What cannot be shown says so in one line (binary, over 1 MB, moved from). A hunk's undo is a quiet icon at the end of its line. The footer is one block: the standing with a dot, "2 of 4 viewed" once a file is marked, the figures (the tab has the count of files) and the layout switch, which is there only when the window has room for `measure::SPLIT` 720 beside the chat: two columns widen the panel to it, one column gives the room back, and a panel made narrower reads in one column; the commit message; the branch at the left and Merge · Open PR · Commit at the right. Without a repository the footer is one line that says so, with Set up git. While a large folder is read it says Reading the folder… |
| The command palette | `PALETTE_WIDTH` 640 on the popover ground, so the chosen row stands out; sessions that need you first, each with its mark, its project and, when it waits, failed or is ready, its state at the right (`LANE_STATE`), projects with their logo and folder, commands with their key caps (the first key a command has) |
| Text in a row | a name, a path, a command, an output line or a label from outside never pushes its row: it gets `min_w_0().truncate()` (or wraps with `min_w_0()` in a card), and what must stay whole beside it is `flex_none`. A name beside other meta also gets a `max_w` (`width::NAME`, a terminal tab `width::FIELD`, a command row's note `width::NOTE`). A button with outside text (the project picker, Set a dev command) may shrink (`flex_shrink_1().min_w_0()`): the kit ellipsizes its label. Quiet diff figures over 999 read 1.2k |
| The git actions of a session | Merge · Open PR as words, Commit as the block. Without a message of the person the commit is named after the first task since the last commit that changed files (`Cockpit::commit_subject`), which stands in the field as its hint; then the block is neutral, and solid once the field has the keyboard or a word, so there is never a second solid button beside Send. Enter in the field commits, Esc goes back to the message box. Open PR rests until the branch has a commit of its own. On the base branch Open PR is Push; without a server it is Push…, which asks for an address first, so there is no dead button; it is at rest until a commit was made since Usta looks. All of them stand at the right edge, the same in every place; not shown where there is no repository |

## Speed

- A row that nobody sees is not built: `lazy(height, always, build)` keeps the room of a row and builds it in prepaint only near the view. Its state is read before that, because element ids differ between the phases.
- A menu is built when somebody points at its row, never for every row.
- `Sidebar` and `SessionView` are cached columns: whatever they show, they must observe (`tests/cached_columns.rs`).
- The side panel is kept too, but only on Changes (`kept::side_panel`): an open diff rests while an agent works beside it. Preview and Terminal are drawn with every tick, so a live device, checks and shells never freeze (`tests/cached_panel.rs`).
- The figures are in `docs/PROGRESS.md` → Performance.

## Keys

One command, one key, the same in the palette, the app menu and Settings (`shortcuts::commands`). Where a popular editor already has a key for the same idea, Usta takes it, so the hands do not have to learn a second map:

| Keys | Command | From |
| - | - | - |
| ⌘K, ⌘⇧P, ⌘P | Command palette (sessions, projects, commands) | Linear and Zed, VS Code, Cursor |
| ⌘1 … ⌘9 | The first to ninth session in the sidebar's order | browser and editor tabs |
| ⌃Tab, ⌘⇧] / ⌃⇧Tab, ⌘⇧[ | Next / previous session | browsers, VS Code |
| ⌘⇧A | Next session that needs you, with the keyboard on its open request | Usta |
| ⌘⇧F | Search the sessions (shows the sidebar first) | VS Code, Zed |
| ⌘B | The sidebar | VS Code, Cursor, Zed |
| ⌘J | The side panel | VS Code, Cursor |
| ⌘⇧G, ⌘⇧V | Changes with the keyboard in the commit message when there is something to commit, Preview | VS Code's source control |
| ⌘⇧D | The device board: the run of this session if one goes, else a new one | Usta |
| ⌘⇧T | The team of this session | Usta |
| ⌃\`, ⌃⇧\` | The terminal, a new terminal tab | VS Code |
| ⌘R, ⌘. | Run the project (sets it up first when there is no approved command), stop it | Xcode |
| ⌘L | Write to the agent | Cursor, VS Code chat |
| ⌘⇧M, ⌘⇧I, ⌘⇧E | Permission mode, model, effort | Claude Code desktop |
| ⌘N, ⌘O, ⌘,, ⌘⇧H, ⌘Q | New session, add project, Settings, Home, quit | macOS |
| ⌘H, ⌥⌘H, ⌘M, ⌘W | Hide, hide the others, minimise, close the window (it asks what quitting asks). These are in the menu bar only | macOS |

The menu bar is `shortcuts::menus`: Usta, Edit (the fields' own actions, which the terminal takes too for Copy and Paste), View, Session, Window and Help.

Keys that a terminal program needs (Ctrl+R, F-keys) are left to the terminal.

### Without a mouse

Every place is reached with Tab, in the order it is read: the sidebar's head, Home, Search, New session, the list, Settings; then the page; then the panel. A list of any length is one stop (`focus::Walk`): ↑ ↓ Home End walk it, Enter or Space does what a click does, and the row the keyboard is on is scrolled into view.

| Where | Also |
| - | - |
| The sidebar's list | it begins at the open session; → and ← unfold and fold a group or Earlier, ← on a session goes to its group; Tab goes on to the row's ⋯, ⇧F10 opens the menu at once |
| Home | Tab goes on to the row's steps, its button and its ⋯ |
| The feed | it begins at the last row in sight and stops at what opens: rows, blocks of subagents, their steps, long prompts. → opens, ← closes or goes back to the block, Page Up and Page Down scroll, Esc returns to the message box |
| Changes | it stops at the head of every file and at every line. Enter on a head marks it Viewed, → opens it again, ← goes from a line to its file; Enter on a line opens its comment, Esc there returns to the line. Tab goes on to Viewed, ⋯ and the undo of that file only |
| The device board | the steps are one stop. Enter opens a step, ← → move the lanes sideways |
| The tree of commits | Commits in the palette and in the View menu opens it with the keyboard on it and folds it again. It is one stop: ↑ ↓ Home End Page Up Page Down walk it, Enter opens the commit, Esc closes it, and once more goes to the message box. The rows above and below it are stops of their own |
| A commit | ↑ ↓ Page Up Page Down scroll it, Esc closes it |
| A drawing | it is a stop of the feed: Enter opens it large, there `+` `−` `0` zoom and the arrows move |
| A card that asks | ⌘⇧A scrolls to it and puts the keyboard on it, Tab goes to the first answer; "What an agent asks" has the rest |
| A notice above the message box | ⇧Tab from the box goes to its answers. Answer in terminal gives the terminal the keyboard, and the box gets it back when the question is over, but only from that terminal: a keyboard that is somewhere else stays there |

A click on a row never takes the keyboard from where it was, so typing goes on in the message box. A chat that comes into view while nobody has the keyboard gives it to its message box, also after a start in a new worktree.

## Words

There are two readers. In the everyday app it is one expert who has it open all day: the words tell him what is there and what has happened, never how the app works. In the first run and in every failure it is somebody who knows neither Usta nor Claude Code: see "When something went wrong". Both get few words.

1. **No explanations.** A control that needs a sentence has the wrong name: rename it. What is still worth knowing is a tooltip of at most twelve words.
2. **A line under a setting** only for a consequence that one cannot guess and would regret, in at most six words.
3. **Nothing to show** is one short line and one button.
4. **Never twice.** No count beside its list, no state beside its sign, no key beside a row until the pointer is on it, no name beside its own page.
5. **A button** is a verb (`Merge`), with its object only when the object is not on the screen (`Open terminal`). An ellipsis on what opens a dialog or asks for more.
6. **A place** is a noun (`Home`, `Permissions`, `Side panel`), also in the palette, the menu bar and the shortcuts; the verbs that people type live in the command's `keywords`.
7. **A state** is one or two words, the same everywhere: Needs you, Working, Ready for review, Idle, Done, Failed, Checks failed.
8. **One word for one thing:** session, project, worktree, commit, check, run, task (of a session), step (of a subagent), terminal, discard, permissions.
9. **When a visible word goes**, the accessible name and the tooltip keep the whole of it.
10. **Style:** sentence case, no full stop after a label or a single line, no exclamation mark, no "please", "successfully", "you can", "Are you sure".
11. **What an agent does** is told by one table, `ade_core::deeds`: every tool of Usta has its words while it runs, when it is done and when it failed ("Tapping Wait", "Tapped Wait", "Tap Wait"), a test walks the whole catalog. Names come from the toolbox: the device's own name, the app's, the element's; with two devices also "on Pixel 9 Pro". Other servers are told by the server and the act ("Memory: read"). Never a raw tool name or id, never what was typed. What a device tool answers is for the agent: a row opens only when the call failed. In the head of a group each call counts once: "Made 7 device actions, used Memory".

**On the first screen the reader is a newcomer.** He has not met Usta, a shell, a hook or a worktree. Say what the thing is and what it costs before asking for it, name the act, and leave out every word he would have to look up. It stays as short as the rest.

**Stays exact, whatever it costs:** what is being allowed and what "always" will cover; what a delete, a discard, a clear or a quit takes away and what is kept; why something failed and what to do now; money, secrets, and what leaves this Mac. Exact is not long: say the fact, leave out the comfort.

### When something went wrong

Every failure and every first step is written for a newcomer. The tables are `trouble/words.rs` for an agent and `fault/` for everything else; tests hold their length, that no two causes share their words, and that no word of the machinery is in them.

1. **The headline says what happened**, in words he knows, as a fact: "Your 5-hour limit is used up", "No connection to Claude". At most 48 characters. Never a code, a status, "error" alone, or a word of the machinery (hook, PTY, turn, process, StopFailure).
2. **One sentence says what to do**, or what happens meanwhile: "It resets at 15:45, in 2 h 10 min. Your messages wait until then." At most 90 characters. It says what is kept, when he may fear a loss ("The conversation is saved").
3. **The button is the repair**, named by what it does: Continue, Sign in…, Compact, Choose another model, Start again, Answer in terminal. Never OK, Retry or Close.
4. **One cause, one text.** Two causes with two repairs never share a sentence. What Usta does not know it says: "Usta does not know why."
5. **No blame and no comfort.** Not "you", when it is Anthropic's side ("it is not your Mac"); no "sorry", "oops", "unfortunately", "please".
6. **Nothing of the person is thrown away**, and the sentence says so when he may fear it: "Nothing was committed, your message is kept."
7. **No invented facts and no promises.** A time is shown only when Claude Code told it. What Claude Code may do by itself later is not promised: a wrong promise is worse than none.
8. **Said once.** The notice in the chat, one short line in the lists (`trouble::line`: "Limit, resets 15:45"), and one system notice for a trouble of the whole account, however many agents it stops within five minutes.
9. **Claude is who answers, Claude Code is the program** on this Mac. A limit, an overload and a sign-in are Claude's; a start, a crash and a question in the terminal are Claude Code's.

The verbs of the thinking line (`craft.rs`) are the one joke. Leave them alone.

## Open

- the active goal cannot yet say Achieved or Failed: the transcript's `goal_status` record is not documented (see `docs/PROGRESS.md` → Open questions);
- a typed command that starts a listed name (`/security`) still runs the listed one on Enter, as Claude Code's own completion does;
