# Usta design system

The look is called «Лист», the sheet: a black page, a column of text, and a margin beside it where everything that is not text hangs. Since 0.12.0 the sheets lie on glass, the look «Острова»: the window shows the desktop through a wash, and what is read or pressed lies on flat islands on it. Since 0.13.0 there is no sidebar: a strip of capsules stands on top, and under it the middle and the side panel, on Home an island for every session. This file turns it, and the rules in `docs/VISION.md` → Visual design, into code you can call. Start a new screen here: pick a role, then a component, then a token. A view never invents a colour, a size, a gap or a curve.

See every token and component in one window:

```
cargo run -p ade-ui -- --gallery
```

The gallery opens without a store, a bridge or settings, so it is safe to run next to a real Usta. It starts with a table of contents; each section has an id (`ids::gallery_section`), and a click on its name scrolls to it.

## The look in seven rules

1. **Flat glass, in three weights.** `glass.window` under everything; `glass.chrome`, `glass.card` and `glass.pane` for islands, each one colour with alpha; `glass.overlay`, opaque, for whatever covers an island. A view asks `surface::island(material)`, or `surface::rimmed` for a column, and names no fill, alpha, border or shadow itself. On Home the centre has no sheet: islands lie on `glass.window`, and a view asks `home::line::island_frame` or `line_frame`, `surface::capsule` for a heading and for the command island, and `surface::island(Material::Overlay)` for what comes over the lanes and for the palette, which has a layer of its own over the window where nothing else may lie. In a session the centre has no sheet of the shell either: the session asks `surface::rimmed_at(Material::Pane, seam, …)` for the chat, `surface::beneath_a_field(id, lit, cx)` for the message box, and `surface::beneath_what_waits(…, radius::PANE, true, cx)` while a question stands on the box. `ground.page`, `#050505`, is the paper of a pane and the colour of a knock-out. Every grey has equal red, green and blue. Nothing brown, olive or blue-grey: a tint of amber or red over black turns muddy, so a tinted ground is never used.
2. **Depth by density only.** A fill and a hairline, space, type and colour. No upper edge, no gradient, no glow, no well, no inset shadow, no drop shadow under an island on the field, no blur inside the window, no button that moves. What floats (a menu, a popover, a dialog, a toast) is opaque and stands out by its lighter ground and its line. A shadow belongs to `glass.overlay` alone, to what covers an island (`tokens::island::over_shadow`), and `roles::only_what_covers_others_casts_a_shadow` holds that no view makes one. A field on an island of its own, the command island and the message box, shows the keyboard by the hairline of that island in the accent (`theme.ring`, `composer::edge_of`), never by a second line or a glow, and never in the ink, also under a card that waits.
3. **No boxes in the text.** A card surface means one thing: an agent waits for an answer. The code inset is the only other ground inside the chat. Everything else is separated by space or a hairline.
4. **The margin.** Signs, times, counts and who did it hang left of the text, so the text itself starts on one line from the first word to the last.
5. **Turquoise is the agent that works and the one primary action. Amber waits for you, and nothing else is amber.** There is one primary action on a screen, a solid turquoise block; while there is nothing to commit, the block rests in a quiet grey. **A session has a colour of its own, one of six, and nothing shines:** `sessions.inks` on the sign of a session, on the mark of what it does, on its line of work and as the fill of its pill, never as a fill of an island; in the overview of Home on the line and the dot of its branch. What waits for the person is warm: it lies on `surface::beneath_what_waits`, one even fill `glass.card_lit`, no line; without glass `glass.card`, and an amber hairline where the view says `lined`. Nothing is blurred, nothing glows. One question is amber ONCE in a column, on a small thing: a dot of 8 px or a rule of 2 px. Words are never amber, but for the word of a state pill: they say what waits, the dot finds it. What only time can mend does not wait for you: a used-up limit is quiet everywhere until its reset (a grey sign and line, Idle on Home, not counted), and from the reset on it is amber and counted (`TaskSession::waits_for_time`). Red and green only say failed and passed, removed and added.
6. **An icon where a word would repeat.** Roles, actions and states in the margin are icons with their word in a tooltip and an accessible name.
7. **Islands keep 8 apart and 8 from the edge** (`tokens::island`: `EDGE`, `GAP`, `GAP_TIGHT` 4 in a window under 1000 wide) and round by 14 (`radius::PANE`). Islands of one lane of Home keep 8 apart, lanes keep the gap of the window, and so does the message box from the chat. Two chats side by side are one sheet with a seam (`surface::Seam`), square at the seam. Nothing coloured touches a round corner: a knock-out at the foot of an island is `.at_the_foot()` (`surface::Foot`).

## Where it lives

| File, under `crates/ade-ui/src/` | What it owns |
| - | - |
| `look/` | The looks: `ready/*.toml` every value, `parts.rs` the roles, `mod.rs` `cx.look()` and `wear`, `kit.rs` the same roles for the kit, `material.rs` the glass of a look and its plates, `pairs.rs` the rule that moves an ink until it reads |
| `desk.rs` | What is behind the window: nothing, the blur of macOS or a stand-in desk; the stop of the setting, Reduce transparency and Increase contrast |
| `theme.rs` | The fonts and window geometry (`layout`) |
| `tokens.rs` | Spacing, sizes, radii, type, motion; `sheet` (the chat), `leaf` (Home), `press` (buttons), `field` (the living code), `entry` |
| `tokens/` | the numbers of one surface or one concern in a file each: `cursor.rs` the agents' cursors, `waits.rs` how long something stands or is left alone, `scale.rs` the `Size` of what belongs to the text, `island.rs` the edge, the gaps and the widths of the islands, `strip.rs` the strip, `motion.rs` the lengths of every motion |
| `fill.rs` | Colour roles that the kit has no name for: card, inset, hover, menu row, selected, waiting, idle, added, removed |
| `words.rs` | How an action looks: `word`, `control`, `commit`, `offered`, `opens` |
| `contrast.rs` | Tests: every text and control colour against every surface it sits on |
| `session/sheet.rs` | The chat's page: margin, gap, measure, the turquoise rule |
| `session/entry.rs` | One entry of the feed: sign in the margin, one line of text, how entries join |
| `session/hold.rs`, `session/edge.rs` | The text stands still; the first visible line starts whole |
| `home/leaf.rs` | Home's page and its columns, and the rule that shows progress on the board |
| `role.rs`, `emblem.rs`, `marks.rs` | Which icon a role, an action, a device act and a tool gets |
| `lazy.rs` | A row that is built only when it is near the view |
| `field/` | The living code beside the page |
| `strip/` | The strip on top: `doors.rs` its capsules and doors, `pills.rs` the pills, `lay.rs` the arithmetic of their room, `moves.rs` a pill that travels |
| `column_head.rs` | The row and the drag region of the strip and of the heads inside an island, and the room of the traffic lights |
| `home/lanes.rs`, `home/line.rs`, `home/capsule.rs`, `home/overview/`, `home/command.rs`, `home/travel.rs` | How many lanes lie across and whether the overview has room; the frame of an island and of a line; headings; the overview; the command island; a card that changes its lane |
| `session/island.rs` | The islands of a session: the chat, the message box, the question on it, and what scrolls there |
| `command_palette/grown.rs` | The layer of the palette: the scrim, the sheet, and how it grows out of the command island |
| `sidebar/`, `shell/projects.rs` | The list of projects on call: its rows, rooms and keys, and how it lies over the window |
| `panel/trees.rs` | The trees of the tabs `Commits` and `Files` |
| `settings/chapters.rs`, `settings/isle.rs`, `settings/line.rs` | The twelve chapters of Settings, each an island of lines that know the words they say |
| `voice/` | The one door of the voice: a field names a `Spot`, its place and where the words go |
| `segmented.rs`, `choice.rs` | The segmented control and the button that opens a list |
| `key_caps.rs` | A shortcut as key caps, one for every held key |
| `dialogs.rs` | The frame of a form dialog and of every question (`ask`) |
| `focus.rs` | The keyboard's ring and `Walk`: a list that is one Tab stop with arrows inside |
| `signal.rs`, `berkut/` | What a session's mark says in a list; the mark of Usta, at work, at rest, waiting or proud |
| `agent_look.rs` | The sign of one agent among several of the same role |
| `toasts.rs` | The toast column: in-app notices, newest first |
| `session/cards/` | What an agent asks: one frame for a permission, a question and a plan |
| `session/tasks.rs`, `session/queue.rs`, `session/goal_card.rs` | The pinned tasks, the queue, the goal |
| `session/crew/` | The agents of a turn in the chat: which entries belong together (`mod.rs`), the one line and the list that opens under it (`block.rs`), an agent (`row.rs`), the round signs and their flight (`disc.rs`), the words (`told.rs`) |
| `session/subagent/` | What an agent did: its steps and its report, unfolded under its row |
| `session/leaving.rs` | An answered card of an agent: its decision stands for a moment, then its room folds |
| `crew.rs` | What an agent is called everywhere: "Builder 2", "Tester", or the name Claude gave it |
| `motion.rs`, `motion/` | The one motion: `Edge`, `Reveal`, `Toggles`, `glides`, `entering`; `anew.rs` words that say what is done now (`said_anew`), `part.rs` a line with only a part seen, `hover.rs` the fill under the pointer and the press |
| `shell/slide.rs`, `shell/islands.rs` | The panel comes and goes along the spring, the page glides to its new place; the two islands and what lies around them |
| `panel/turn.rs`, `signal/closing.rs` | A tab of the panel that comes from its side; a sign that turns to waiting or to ready |
| `about/`, `release/` | The version of this Usta, what a report says about it, and whether a newer one is out |
| `trouble/`, `session/notice/`, `session/status_line.rs` | What went wrong with an agent: `trouble/words.rs` every sentence, `trouble/acts.rs` which button, `trouble/when.rs` times, `trouble/report.rs` what Copy details takes; `notice/` how it stands above the message box |
| `session/reader.rs` | A long text that scrolls inside its own frame: a request, a plan, a report |
| `page.rs`, `surface.rs`, `widgets.rs` | Page column and titles; islands, rows, plates and card surfaces; small shared pieces |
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

The key is the name of the role in a look file (`crates/ade-ui/src/look/ready/*.toml`); the values are those of the black look. A look is one TOML file, read once into `Look` and worn through one door, `look::wear`, which dresses GPUI Kit from the same roles (`look/kit.rs`).

**A view asks for a colour** from `cx.look()`, `fill::*` or `cx.theme()`; a size and a length of motion are a token. The fills, `code::source_text`, `code::text_color` and `Sign::ink` take `cx` for that. The tests `roles::no_view_names_a_colour`, `no_view_names_a_size` and `no_view_names_a_curve` read the sources and name the line that breaks it: they refuse any number inside `px(…)`, a share inside `opacity`, `alpha` and `mix`, a hex colour anywhere in a string, and the colours the kit thinks up by itself (`theme.blue`, `chart_1`). A length of time may stand only as a named constant of the files listed in `roles::CLOCKS`.


| Role | Key | Call | Value | Use |
| - | - | - | - | - |
| Ground | `ground.page` | `theme.background`, `theme.sidebar`, `theme.title_bar` | `#050505` | the paper of what is read and every knock-out; under it lies the glass, see Glass |
| Inset | `ground.inset` | `fill::inset(cx)` | `#0d0d0d` | a code block, the terminal, key caps |
| Waits | `ground.card` | `fill::card(cx)` | `#141414` | the card of an agent that waits, nothing else in the chat |
| Popover | `ground.popover` | `theme.popover` | `#161616` | menus, the palette, dialogs, toasts, cursor labels |
| Hover | `ground.hover` | `fill::hover(cx)` | `#1a1a1a` | a row or a word under the pointer, on a pane; on `glass.chrome` a plate of glass |
| Selected | `ground.selected` | `fill::selected(cx)` | `#222222` | the current row or option, its text in `foreground` |
| Menu row | `ground.menu` | `fill::menu_row(cx)` | `#262626` | the lit row of a menu; on a popover the hover fill would not be seen |
| Pressed | `ground.pressed` | `fill::pressed(cx)` | `#2a2a2a` | a word or a row held down |
| Hairline | `line.hair` | `theme.border` | `#242424` | every 1 px line, written `border_1()`, `border_t_1()` … or `h(layout::HAIRLINE)`, never `border(layout::HAIRLINE)` |
| Field line | `line.field` | `theme.input` | `#656565` | the line under a field, the edge of a toast |
| Switch, off | `line.switch` | `theme.switch` | `#757575` | |
| Scrim | `ground.scrim` | `theme.overlay` | black at 65 % | under every dialog, over the whole window |
| Text | `ink.text` | `theme.foreground` | `#ededed` | |
| Quiet text | `ink.quiet` | `theme.muted_foreground` | `#9b9b9b` | meta, hints, signs in the margin |
| Control | `ink.control` | `fill::control(cx)` | `#c8c8c8` | a live control: Auto, Opus, High, Show all |
| Readout | `ink.idle` | `fill::idle(cx)` | `#7f7f7f` | a figure, a chevron, a hint, a task that is still to come. Too dim for a lit row: there it turns into `fill::idle_lit` |
| At rest | `ink.at_rest` | `fill::at_rest(cx)` | `#5f5f5f` | a tool of a row that nobody points at |
| Off | `ink.off` | `fill::off(cx)` | `#5a5a5a` | what cannot be used now, without a plate |
| Agent, a word | `accent.agent` | `theme.primary` | `#2ddcc8` | words of the agent and the one primary action |
| Agent, a sign | `accent.mark` | `theme.ring` | `#2ddcc8` | a ring, a dot, a tick, a rule, progress, the eagle, the line of a field that has the keyboard. A light look needs a deeper turquoise for words than for signs, so never take one for the other |
| Waiting | `state.waits` | `fill::waiting(cx)` | `#f7b53c` | what waits for the person: a dot, the tint of the warm sheet under it (`glass.card_lit`), and without glass a hairline around it. Never a button or a counter; the one amber word is that of a state pill (`pills.waits`) |
| Passed, failed | `state.passed`, `state.failed` | `theme.success`, `theme.danger` | `#5cd67a`, `#ff7a7a` | short words, dots, figures of a diff |
| Added, removed | `diff.added`, `diff.removed` | `fill::added(cx)`, `fill::removed(cx)` | `#00c853`, `#ff2d3d` at 10 % | the ground of a diff line. Both have one weight: the red used to shout |
| Drawn outline | `drawn.edge` | `cx.look().drawn.edge` | `#3d3d3d` | the outline of a node, a lifeline, the base of a chart |
| Series | `drawn.series` | `cx.look().drawn.series` | `#17a998`, `#7d86f2`, `#d0609f`, `#3f9be0`, then `#6a6a6a` | the series of a chart, in this order, never by rank. The order passes the colour blindness checks on the page's black; from the fifth series on everything is the one grey. The accent is only for what the drawing calls the one thing that matters |

Turquoise has two roles: `accent.agent` for words and the one solid button, `accent.mark` for signs, rings, lines and progress. They are one colour in a dark look and two in a light one, where a word needs 4.5:1 and a sign 3:1, so a tick, a dot, a rule or an icon takes `theme.ring`.

An agent that shares its role with another working one, or shares a device with it, also gets its own sign: a shape and a colour from its id (`agent_look::sign_of`), one of six shapes in one of four colours. The session's own agent is the turquoise hexagon. Alone, a subagent needs only the icon of its role.

`cargo test -p ade-ui --lib contrast` checks the pairs on every surface they meet: 4.5:1 for text, 3:1 for controls and rings.

Status is never colour alone: a dot comes with a word, or with a tooltip that says it. Selected is always stronger than hovered, by its fill and its brighter text, never by a bar.

## Glass

The window is glass, the islands are sheets of denser glass on it. The key is the name in the table `[glass]` of a look file; `black.toml` and `light.toml` write theirs, and a theme of one's own may write any of them.

| Token | black | light | Use |
| - | - | - | - |
| `glass.window` | `#0000009e` (62 %) | `#e8e8ed8c` (55 %) | the wash over the desktop, painted once under everything; the field between islands |
| `glass.clear` | `#00000080` (50 %) | `#e8e8ed6b` (42 %) | the wash of the stop `Clear` |
| `glass.field` | `#060607` | `#ececef` | the window without glass |
| `glass.chrome` | `#141416c7` (78 %) | `#ffffffd1` (82 %) | the strip, the status bar, the capsules and the command island of Home, the message box of a session |
| `glass.card` | `#101012d1` (82 %) | `#ffffffdb` (86 %) | a session on Home |
| `glass.pane` | `#050505f5` (96 %) | `#fcfcfcf7` (97 %) | what is read for long: chat, diff, terminal, a page |
| `glass.overlay` | `#1c1c1f` | `#ffffff` | whatever covers an island; opaque |
| `glass.hair` | `#ffffff21` (13 %) | `#00000030` (19 %) | the 1 px line around an island |
| `glass.shadow` | `#0000006b` | `#00000029` | under `glass.overlay` only |
| `glass.plate` | `#ffffff10` (6 %) | `#00000012` (7 %) | under the pointer, on `chrome` |
| `glass.plate_lit` | `#ffffff1b` (11 %) | `#00000021` (13 %) | under what is chosen, on `chrome` |
| `glass.plate_down` | `#ffffff22` (13 %) | `#00000028` (16 %) | under the press, on `chrome` |
| `glass.card_lit` | `#231e15d1` (82 %) | `#fff5e4db` (86 %) | an island that waits: the card with 8 % (light: 12 %) of amber, as dense as `glass.card` |
| `sessions.inks` | `#3ad6c4 #74b3ff #f590cd #c6dc52 #b9a8fa #e3a0f7` | `#055d54 #144c9c #9a226d #435906 #5136c0 #7a2591` | sign, mark, line of work, fill of the pill of a session; the same in all dark and in all light looks |
| `pills.share` | 0.17 | 0.13 | how much of its ink the fill of a pill takes (Graphite 0.12, High contrast 0.06) |
| `pills.waits / failed / passed` | `#f7b53c / #ff7f7f / #5cd67a` | `#894d00 / #b30000 / #006a29` | the word of a state pill |

A look that writes no `card_lit` gets it from its card by the rule of the table, and a theme of one's own inherits `[sessions]` and `[pills]` from its base. A look that writes no `[glass]` gets it from its ground: the wash is black (dark) or the page a little darker (light), `chrome` is `ground.card` (dark) or `ground.popover` (light), `card` is `ground.inset` or `ground.popover`, `pane` is `ground.page`, `overlay` is `ground.popover`, with the alphas above; the hairline is `ink.text` at 13 % (dark) or black at 22 % (light).

Two variants every look answers:

- **Opaque** (the stop `Off`, Reduce transparency, full screen, a test): the window paints `glass.field`; the islands keep their fills and are solid steps over it.
- **Increased contrast**: the wash is 86 % (dark) or 88 % (light), `chrome` and `card` at least 97 %, `pane` 99 %, the hairline 42 % or 52 %, and every text ink reads at 7 to 1.

The rule of the tests (`look/material/tests.rs`): every text ink reads at 4.5 on `chrome`, `card` and `pane` over a white and over a black desktop, through both stops of the wash; the same inks read on every plate over `chrome` over a white, a black and the two colours of the picture desk (idle text 4.5 under the pointer and 3 under a choice, a coloured mark 3); the two palest inks read no worse than on the page; the hairline of an island stands 1.3 from the field and from its own fill; a chosen plate 1.3 to 1.45 from its sheet, the one under the pointer at least 1.12; with and without glass.

What lies on `chrome` takes its plates from `surface::Plates::of_chrome` (`surface::chrome_row` for a row) and never an opaque grey of the page: that grey is lost on a sheet that takes the tone of the desktop. What must cover words takes `Plates::beneath`. A list that is cut gets a hairline (`commits::cut_below`), not a fade.

Added with the colours of sessions: the warm sheet stands 6 from its pane (CIE76) over every desk and stays a tint; the inks of signs are the written ones on glass and 15 apart; the sign reads at 3 on every island, plate and warm sheet; the word of a pill at 4.5 on its fill; text, soft, quiet, the amber word and code at 4.5 on the warm sheet and on a row of it; the three levels of text 5 apart on `Tinted`. What waits moves no ink. Added with the islands of Home: every ink reads on a card on the field, under the pointer and held, and on the warm sheet on the field and on a row of it; the warm island stands 6 from a card beside it; text, soft and quiet stand 5 apart on `Tinted` and on `Clear` (`pairs::held_apart`).

The stand-in desk of a picture: `USTA_DESK=white|black|picture`. A picture never shows the blur of macOS.

What is behind the window is known in one place, `desk.rs`: nothing (a test window, which is opaque), the blur of macOS (a real run alone asks for it, and switches it while it runs), or a stand-in desk under the wash. `Settings` → `Look` → `Glass` has three stops, `Clear`, `Tinted` and `Off`. Reduce transparency and Increase contrast of macOS are read when Usta starts and each time its window comes to the front.

An ink that does not read on a sheet of glass gets no second value: it is moved by the rule that mends a theme of one's own (`look/pairs.rs`), when the look is worn and only while glass shows through. Without glass, and in a full screen, no ink moves.

The theme of the kit is untouched: `theme.background` stays the opaque page, so every kit component that paints it (a dialog, a sheet, key caps, tabs, a toggle) stays opaque, and so do the knock-outs, the places that paint the page over a pane to cover what scrolls under them. `glass.pane` is as dense as it is because of them.

A column keeps its width and gives its island the gaps, 8 to the edge and 4 of the gap, less under 1000. The status bar and the strip of the demo stay edge to edge, as strips of `glass.chrome` with a hairline above.

Sizes of the islands (`tokens::island`): `COLUMN_LEAST` 264, `OVERVIEW` 400, `OVERVIEW_LEAST` 320, `DRAWN_FROM` 1424, `THREE_FROM` 984, `SHARES` 372 : 324 : 304, `PAD` 12; `COMMAND` 640 wide and `COMMAND_HIGH` 56, `SETTLES_FROM` 8, `PALETTE_FROM_THE_TOP` 0.1; `CHAT_KEEPS` one third, the share of the middle the chat keeps above a question. `tokens::home`: an island of a session is 118 high, a capsule 28, a row of a branch 34, a bar of a check 6; `ROWS_AT_ONCE` is 4. The palette is round by `radius::PANE`.

## Type

The system font for text, its mono for code and paths, JetBrains Mono in the terminal. `Type` in `tokens.rs`:

| Call | Size / line | Use |
| - | - | - |
| `type_display` | 34 / 42, 600 | the sentence of Home while nobody asks, the title of a page |
| `type_heading` | 28 / 36, 600 | a page title |
| `type_chapter` | 15 / 24, 500 | what the person said. It is no headline: the rule, the time and the space above it open the chapter, not its size (the owner, 2026-12-24) |
| `type_opening` | 26 / 34, 400 | the one question of an empty chat |
| `type_title` | 17 / 24, 600 | a card's question, a section |
| `type_prose` | 16 / 27 | what an agent says |
| `type_living` | 15 / 24 | the message being written, and a long one that was sent |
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

In the margin: the time and the 2 px grey rule of what the person said (turquoise would say that the agent spoke), the icon of a role or an action, "3/5" of the tasks, the target of the goal. Nothing in the margin is a word, except a time or a count.

Space says what belongs together (`Shape::gap_after`): entries of one kind touch, `HALF` 13 between text and entries, 16 after what the person said, 24 around a waiting card. A new prompt opens a chapter: `CHAPTER` 48 of plain space above it. No line divides the turns. A short prompt whose last line would hold one word is shared out over its lines (`prompt::balanced`).

**The text stands still under the reader** (`session/hold.rs`). When a card or a notice comes or goes, when a turn ends or a row leaves, the chat remembers where the topmost visible entry stands, and the last entry keeps at least the height that leaves it there; what is new fills that room first. So the text only ever moves up, by no more than the height of what is new, and that is eased.

While the feed follows its end, its first line is whole: `edge::clean_start` covers a line whose letters the top edge cuts. A feed that the person scrolled is shown as it is.

Home hangs its signs in a lane of `home::SIGNS` 24 left of the text, on a page `leaf::PAGE` 912 wide. All its rows share one width for the title (`leaf::Columns`, `home::TITLE_SHARE` 40 % of the text), so what happens now stands on one line from the first row to the last. Under `leaf::ANNOTATED` 760 the title takes the whole line and what happens goes under it. The pages of the person keep the wide margin `leaf::MARGIN` 132.

## First run

Until the first chat opens there is one step in the middle of a black window: no sidebar, no living code, nothing to choose between (`home/welcome/`).

- **One step at a time, not a wizard.** Claude Code, then the account, then the project. Nobody presses Next: each step checks itself and goes when it is done. What is there already is never asked for, so a person who has everything sees only Choose a project.
- **The headline is the act** ("Install Claude Code", "Sign in to Claude", "Choose a project"), never the fault. One line under it says what it is and what it takes. Then the button, and only then the exact command, one quiet mono line with a copy icon: it is there to be read, not to be typed.
- **Nothing jumps.** The mark with the name, the headline, the line, the button, the command, the path and See a demo keep their height on every step (`welcome::STEP` and fixed slots). What moves is what happened: the rule of the path fills and its tick draws over `ROOM` 300 ms, the next step comes in over `BASE`.
- **The path** is three lanes of `welcome::LANE` 176 under hairlines. A lane that is done has a tick, whose room is always kept, and says what was found: "Claude Code 2.1.357", "Claude Pro", the name of the project. It is not pressed and does not look as if it were.
- **A look that is quick says nothing.** "Looking for Claude Code" comes only after 700 ms; a slow shell is named after 10 s, with nothing to press, because Usta keeps asking.
- **What runs, runs in sight.** Install, Update and Sign in open a dialog with a terminal and the same command (`readiness/step.rs`). Its title is what the person does now ("Go on in your browser"), the line under it what happens then, and only under these stands the terminal, with the command below it. It closes by itself when what it was for is there, whatever the program still says. The look that follows says what it looks at ("Checking that it starts…") and has no Cancel, because there is nothing to cancel; when a slow shell makes it longer than 4 s, Close comes. When nothing changed it stays, the reason is on its screen, and Try again is the answer.
- **After the folder** a session with the defaults starts at once, without the New session form, and the keyboard is in the message box. A folder dropped on the window does the same.
- An example of a first task is a quiet line that fills under the pointer and then says "Add to message": it puts its text into the message box and sends nothing. The next example takes the place of the last one; words of the person stay, and the caret stands behind them.
- **The question and its examples stand still.** Their place comes from the height of the window alone (`blank::place_of_the_question`), as if a notice stood above the message box already, so nothing moves when one comes or goes. Where there is no room for both they go as a whole; they never slide under a pointer.
- **The side panel is hidden on a fresh install** (`Layout::fresh`). The person opens it, or it comes by itself once, with Changes, when an agent has changed the first file and the window has room for it beside everything else (`cockpit/side.rs`). Whoever has a kept layout keeps it.
- **A few questions of Claude Code** may come before the first message: how it should look, how to sign in when nobody is, and for every new folder whether it is trusted. Nobody promises a number. The notice says beforehand that they come and that the message can go after them, and "What should Claude do first?" with its examples steps back into quiet ink, so one thing at a time asks. Once the terminal is open, the notice says what is asked and which keys answer it; the words for the first setup fit every step of it, because Usta cannot see which one stands there. Claude Code marks "No, exit" for the folder (2.1.357), so there the words name the arrows first. After a key in that terminal Usta looks at once whether the next question stands there.
- **The demo** is a second window with a strip along its bottom, "This is a demo. Nothing in it is real.", and Close the demo. New session and Add project say there that they belong to the real one.

## The living code

`field/` draws faint code tokens, the sign that a machine works here. It is only where nobody reads: in the outer margins of a chat without a panel (`beside_text`) and beside an empty chat (`beside_nothing`), in both only while no side panel is open. Not on Home since 0.13.0: nothing but islands lies on the glass of the window. Never in the reading column, in the strip, in the side panel, under data, or beside the first tasks. It is lit near the pointer, moves only while an agent works or the pointer does, and stands still under Reduce motion.

**No token is cut.** Three strangers of three took "await chisel" at the edge of an empty panel for a fault of the drawing. A token is drawn whole or not at all: it ends inside its zone, it fades and breathes as a whole word (`Zone::ink_of_a_word`), and nothing with a ground of its own ends across it.

## Spacing and size

`space::S0_5` … `space::S12` = 2, 4, 8, 12, 16, 20, 24, 32, 40, 48. Parts of one control sit closer than related controls, groups closer than sections. Heights come from `size`, never from `space`: `ROW_SM` 28, `ROW` 32, `ROW_LG` 36, `ROW_XL` 40, `SUBBAR` 44, `ROW_TWO` 48 (an active session in the list of projects), `HEAD` 52 (the strip and every clearance under it: toasts, the list of projects, the foot of the demo), `ISLAND_HEAD` 46 (the head of a session, the tabs of the panel, the head of a page inside an island, a running head, the axis of the line of work). An entry of the feed is `sheet::ENTRY` 26.

**What belongs to the text is a `Size`** (`tokens/scale.rs`), not `Pixels`: the letters, the heights of lines and rows, icons, the widths that hold words. `at(32.)` makes one, among the tokens only (`sizes::a_size_of_the_text_is_made_among_the_tokens_only`). Spacing, radii, hairlines, the head of the window, devices and drawings stay `Pixels`. Every method of style takes a `Size` as it took `Pixels`: `.h(size::ROW)` is written as before. Arithmetic with `Pixels` works and gives `Pixels`. Where a function wants `Pixels`, write `size::ROW.px()`; where it wants a number, `team::ROW.points()`. The size is chosen as said below. Not `Rems`, as the plan had it: 176 places count with these sizes, and `Rems` give their pixels only to one who holds the window. A `Size` knows the scale of its thread, so the arithmetic stays as it was written.

**The size of the text is chosen:** 90, 100, 110, 120 or 130 %, with ⌘+, ⌘− and ⌘0, in the menu View, in the palette and in Settings, Look. `prefs::Prefs::text_size` keeps it, `text_size::follow` puts it on: it sets the scale of `tokens::scale`, dresses the kit again with its own `font_size` times the scale and redraws. The terminal keeps a size of its own. What grows: letters, lines, rows, icons, the widths that hold words. What does not: spacing, radii, hairlines, the head of the window, devices, drawings, the columns the person has set. A list that remembers the heights of its rows forgets them with `text_size::keeps_its_rows_whole(&list, cx)`. A dialog is as wide as `text_size::within(width, window)` allows. `USTA_TEXT=130` sets the size in a driven debug build. The panel is never narrower than its words (`layout::panel_range`): 320 at 100 %, 369 at 130 %. The width the person chose comes back with the smaller text (`Cockpit::wished_panel`). What is asked in Team is shown whole, up to eight lines, and ends with `…` when it is longer (`team/whole.rs`).

Radii: `MD` 5 for rows, buttons and tabs, `LG` 7 for code blocks, cards, menus, toasts, dialogs and the palette. `XL` 12 is the old boxed card that is on its way out.

Controls use the kit's medium size, the default: do not call `.small()` on a `Button`, an `Input` or a segmented `TabBar`.

**The strip** (`strip/`, `tokens/strip.rs`) stands where the sidebar's navigation stood until 0.13.0. Capsules are `surface::capsule` of `size::ROW` 32 with doors of `strip::PILL` 26 inside, `strip::INSIDE` 3 from the capsule and `strip::BETWEEN` 2 apart. From the left: `[Home | Projects]`, `[pills | +]`, room, `[N need you]`, `[limits]`, `[search | panel]`; the feather of a newer Usta beside the eagle, only without the bar. Words from `strip::WORDED_FROM` 1184, limits from `strip::LIMITS_FROM` 1000. No word stands on the bare glass.

**A pill** is the sign of its session, the short name in `ink.control`, medium and full ink for the open one; an amber dot after the name when it waits, never a ring, and a red cross when its checks fell; the plate of `Plates::of_chrome` under the open one, also under the one beside it. State is said by the dot and by the spoken name, not by colour alone. Names come as room comes: the open pill first, then whole names, then the long ones share the room, at most `strip::NAME_MOST` 132 and at least `strip::NAME_LEAST` 64; then the first pills are named and the rest are signs; what has no room at all folds into `+N` (`strip::MORE` 56), a menu of all the rest that scrolls.

**The list of projects** is `Material::Overlay`, `strip::POPOVER` 300 wide, under the strip at `island::EDGE` from the left, as tall as its rows and no taller than the window leaves, over a scrim without a tint that swallows the click that closes it. At its foot stand Commits, Files and Settings.


- The pills stand in the order pinned, needs you, working, and the lanes of Home take the same rule, `HomeKey::of`; the list of projects goes by project alone; a session at its limit stands in Working with the sign of a pause. A session cut off by the end of Usta stays under Needs you until it goes on or is archived, at most three days, and one that was open when Usta closed keeps its place for the same three days (`CockpitState::is_open`). The order holds while a hand is near: the pointer moves over the pills or the list, or ⌘ is down.
- A row of the list of projects: the sign, the short name in `foreground`; beneath it what the session does in `muted_foreground`, in `foreground` when it needs you; on the right `3/5` while it works, is at its limit or was stopped. An ended session has one line and its age. The time of a long step stands only when it fits whole.
- The palette tells the same line in a lane of its own (`width::LANE_TOLD`), steps at its end; when a row is too narrow, the project goes first.
- **Before a title** stands the sign of the session, nine dots in its colour (`signal::own`); **the state** stands after the name, one per row (`signal::mark`): ring works, quiet ring silent or starting, amber dot needs you, red cross failed, pause at the limit or a message is queued, check ready, quiet check answered (also with steps left), quiet dot not started, dash stopped. No eagle here: it stands in the line that works, once.
- A resting session is one 32 px line under its project: the sign, the title in quiet text and, once it ended, the age. One that is ready for review has the tick, bright text and a second line with what came out of it.
- Ended sessions do not take a line of their own: "3 earlier" comes at the end of the project's row under the pointer or the keyboard. Unfolded they are listed newest first, eight at a time with "Show more", read from the store only then; "Archived" is the last line of it. A click opens the history.
- A session has one menu on its pill, in the list of projects and on Home, on right-click, ⇧F10 and, on a row and an island, on the ⋯ that comes over the end of the row under the pointer or while the keyboard is on it: Rename…, Pin / Unpin, then End session for a running one, or Resume and Archive for an ended one, and Delete… last in red. The menu is built only for the row somebody points at.
- A project is one row of `ROW_SM` with its logo, grey until the pointer is on it (`sidebar::quiet_logo`). Without sessions a click opens its page. The + beside Projects adds one.
- Only one thing is selected at a time: a page, a session or a project.
- **Commits and Files are tabs of the right island:** Changes, Preview, Terminal, Team where it is, Commits, Files. These two have a head with the name of the project (`ids::PANEL_PROJECT`), the distance to the server beside it, and `+` on Files. Beside Home and the page of a project the island offers these two alone. A commit is read in the middle and its tree stays beside it. Where a tree goes on it is cut by a hairline (`commits::cut_below`, `cut_above`), not by a fade, which would be a dark band on glass.

Widths: `PANEL_WIDTH` 480 (320–760), `fixed` in the kit's resizable row, so a resized window or a revealed panel changes only the session column. The least window is 880 × 678 (`layout::WINDOW_MIN_HEIGHT`): 640 as before, 44 more for the strip in place of the 8 of the old edge, 6 less for the lower heads.

## Column heads

The strip, `HEAD` 52 high, begins at `column_head::lights_room()` after the traffic lights, which stand at 19, 19 (`layout::TRAFFIC_LIGHTS`); in full screen it begins at 12. It holds a kit `TitleBar` behind its contents: every empty part moves the window and a double click zooms it, while a press on a control stays with the control. The islands begin right under it (`Around.top` is 0).

An island begins with a head of `ISLAND_HEAD` 46 (`column_head`, while `strip_head` draws the strip), so the session header and the panel tabs share one line, and it moves the window by the same rule. `Rule::Ruled` draws the hairline under the session header and the panel tabs. Board, Variants and Code keep the head of a page inside the island; Settings and the page of a project have none or a running head over their text.

The counter "N need you" is a capsule at the right of the strip, always there when somebody waits, on Home and with the bar too, with its keys from 1184 wide and a number under it. It runs `NextNeedsYou` (⌘⇧A): the next session that asks or has failed checks, and only when there is none, the next one ready for review. The status bar does not say it again.

## Adapting to the window

A new or resumed Claude Code session leaves the side panel as the person had it: hidden stays hidden, an open tab stays. The chat is where he works, and the raw terminal beside it would be a second copy of it. Codex and Shell sessions open the terminal, because they live there. Answer in terminal and Show terminal bring it when it is needed. A terminal that Answer in terminal brought is lent: it leaves with the next message that goes in its own session, and the panel is again what it was, hidden or on its tab. While a terminal has the keyboard, or another session is open, it stays for the message after that. It never leaves by itself when the question is answered, because the page would slide under the pointer. A terminal the person opened, or a tab he picked meanwhile, stays.

The window keeps the middle column at least `layout::CENTER_MIN` 440 wide; its island is narrower by what lies around it, so two chats side by side in the narrowest window are 432 each. Whether the panel or the second chat shows is decided in one place, `cockpit::fit` (`cockpit/frame.rs`), from the window's width, their measured widths and what the person asked for:

- the chat keeps its panel beside it down to the least window;
- Home lays itself by the room it has (`home/lanes.rs`): the overview as drawn, 400, from 1424; 320 wide while three lanes of 264 fit beside it, from 1136; three lanes without it from 984; two with `Ready` under `Working` while each has 264; else one. Where it has no room, ⌘J calls the overview over the lanes;
- a folded column comes back by itself when the window is wide enough again. A column the person hid stays hidden at any width;
- the panel alone gives way too: it is never wider than the window less `CENTER_MIN`, and its own width comes back with the room (`Shell::widest_panel`).

A maximized terminal belongs to its session and its tab: ⌘L, another session, another panel tab and a new session bring the chat back, and ⌘J and ⌃\` hide it like the panel it is. When one of these two keys hides the terminal that had the keyboard, the message box gets it.

The list of projects is called with `Projects` in the strip or ⌘B; the panel of a session and the overview of Home are turned with the last door of the strip or ⌘J. The tooltips say Hide or Show for what the button does now, whether the column was hidden by the person or folded by the window. A panel revealed for the first time opens at `PANEL_WIDTH`, not at its minimum. The window's place, the width of the panel and its tab, what was hidden, the pins and the folded groups come back after a restart (`layout.json` beside `settings.json`, written after `SAVE_DELAY`); a missing or unreadable value, or a window no screen would show, takes the default.

Inside the session column the composer's measured width (`composer::room`) also drives the header, so one width decides both:

| Room | Composer | Header |
| - | - | - |
| Roomy, from `COMPOSER_ROOMY` 500 | every word, "86k of 200k" | title, place, checks and status with their words |
| Snug, from `COMPOSER_TIGHT` 400 | the share alone: "43%" | the checks keep their word in a tooltip |
| Tight, under 400 | closer words; Compact carries the share; no Goal while Stop shows or a goal is being written | the status is a dot with its word in a tooltip, the mark shows only while the agent works |

The composer takes off its width what else has to fit in its row before it picks a line of the table: Stop, Compact and a mode longer than Auto. Nothing in the row is ever cut off; if words still do not fit, the mode's label ends in an ellipsis and its tooltip says it whole.

The title and the place under it truncate at their end; the header's buttons never shrink.

Height: the pinned tasks are folded to the current one; once the person opens them, their choice holds. A request takes its room from the feed's real height (`Held::fit_beside`), in whole lines, so its title and its answers are in sight together in the least window. A question on the island of the message box takes at most two thirds of the middle and scrolls inside its island beyond that, so the chat above it and the box under it always stay.

## Motion

Motion says that something came, changed or left. Nothing moves to be noticed, and buttons never move.

**One curve for everything that opens, closes or folds:** `1 - (1 + wt)·e^(-wt)` with `w` 20.9 (`tokens::motion::SPRING`), the spring measured in the owner's references: half way after 80 ms, 90 % after 190, at rest after `OPENS` 430, never past its place. Whoever needs it takes `motion::Reveal` (a fold), `motion::Edge` (anything with a frame and words) or `motion::glides()` (a value that goes to a new place); a view never writes an ease of its own. The kit's own springs are set to the same one in `theme.rs`.

1. **The frame moves, the contents stand.** What is inside is at its final place from the first frame. The edge uncovers it, its words come by opacity `WORDS_WAIT` 90 ms later over `WORDS_COME` 170 ms. Nothing re-wraps on the way.
2. **What stands before and after travels, what stands in one state only fades where it is.** The round signs of a team fly from their stack to their rows, the page glides when a column comes.
3. **Leaving is quicker than coming:** the words are gone after `WORDS_GO` 60 ms, the frame after `LEAVES` 360.
4. **Something that turns back half way goes on from where it is** (`motion::turned_at`), without a jump.
5. **Words that say what is done now: only the end that changed moves, and never two ends at once.** What the old and the new words begin with, by whole words, stands. The end that changed leaves upwards over `NOW_GOES` 90 ms, then the new end comes from below over `NOW_COMES` 200 ms, both by `space::S1`; no frame shows a line that was not said. Words that stood for less than `NOW_STOOD` 400 ms are replaced at once. `motion::said_anew(id, text, draw)` holds it: `draw` gets a line, the part of it that is seen (`motion::part_of`, or `Part::lit` for a line with colours of its own) and whether these words stand or leave; nobody hides letters by hand, and a line that already has the one tick says `.on_the_beat()`. Until 0.12.0 the rule was a cut: the old words went in the same frame and the new ones came over 170 ms from 4 px below (`motion::entering`). Words elsewhere keep that until someone asks, and words that open with their frame keep rule 1. GPUI has no blur for content and none is imitated.
6. **A finished thing gets smaller:** it stands for a moment so that one sees it end, then folds into its result.
7. **What a key calls is there at once, what the pointer calls comes softly.** New in 0.12.0. The palette and a tab of the panel ask `window.last_input_was_keyboard()` in the frame the thing is called. A key is pressed a hundred times a day and the eyes are already where the thing will be, so motion there is only a wait; the pointer has just travelled, and a short motion (160 to 170 ms, 4 to 8 px) says where the thing came from.
8. **A sign that says "it is done" comes, it is not swapped in,** and only before the eyes of whoever saw the work. `signal::Flag` knows which turns are shown: to waiting the ring closes, to ready the tick grows from `SIGN_COMES_FROM` 0.6, never from a point, both over `TURN` 240 ms. A turn to ready that nobody saw is simply there.

- **An answer moves nothing above the card.** What was asked fades within 60 ms, the plate folds over 360 ms from the height the foot left it, the word of the answer comes at 50 ms over 120.
- A refusal of a helper's request stays in the feed as a quiet row, it is a decision of the person and the words of the agent after it are about it. An allowed command stands as the same row for 1.6 s and leaves only when nothing is under it; words that are already there are never moved. A new card takes the room of such a row at once.
- Under an open card the status line has the amber eagle, "Waiting for your answer" and the time. In a window lower than 700 pt there is no such line, the command needs the room.
- The line of the message box under an open card is `border`; `foreground` once somebody clicked into the box or something is written there. Never turquoise.

| What | How |
| - | - |
| The pointer over a row | the fill fades in over `FAST` 120 ms and, when the pointer turns back half way, goes on from where it is in both directions (`motion::hover_fill`; a view never writes this itself) |
| A press | what a click opens shows the press at once and without a fade, on `fill::pressed`, and lets go with the button wherever that happens. A row that opens nothing shows none, and a control inside a row presses only itself. `surface::pointed_row` does it; on Home `Keys::walkable` does it for its line through `motion::pressing` |
| The words of what is done now | in the list of sessions, on Home and under the chat, and the step beside the clock: rule 5. Under the chat it rides the one tick and asks for no frame of its own |
| A tab of the side panel | a page among pages that stand side by side comes from the side its word stands on, `space::S2`, over `WORDS_COME` 170 ms; a second click half way keeps the share it had reached; from the keyboard it does not move (`panel::turn::Turned`). The body that leaves is cut in its frame |
| The command palette | from a key it is there and gone in one frame. Called with the pointer on Home it grows out of the command island over `OPENS` 430 ms on `Edge::shown`, and a click beside it sends it back over `LEAVES` 360; in a session it settles from 8 px above its place over `BASE` 160. The scrim comes and goes over `BASE` (`command_palette/grown.rs`) |
| A question on the message box | it grows upward out of the box over `OPENS` 430 while the chat gives way; the answered one is the box again in the same frame, and folds into its line in the chat |
| A pill or a card of Home that changes its place | a pill travels sideways to its new place, a card between the lanes, by the same engine as a row (`strip/moves.rs`, `home/travel.rs`): flat, on opaque ground, no glow. A pill farther than five goes out in 60 ms and comes up in its place in 170; while it travels it wears the plate of the open one itself |
| A turn that ends in sight | the tick of the ready session comes by rule 8, in the list and on Home, while its words turn beside it |
| A new entry | opens its room by the spring, its ink follows as above. What the person said waits `SAID_WAIT` 205 ms, so its letters are never seen cut in half: when they show, at least 92 % of their line is open. A message with files waits only 60 ms: its first line is whole by then, and what stood in the message box is hardly gone before it stands in the chat |
| Subagents that start together | one after another, `STAGGER` 70 ms apart; in the closed line of a team each new sign slides out from under the one before |
| A new reply | its words follow each other by `WORD_STEP` 28 ms, 420 ms in all |
| A row that changes its place | it travels 430 ms on `glides()`, on opaque ground above the others, which part on the same curve. Farther than five rows it goes out in 60 ms and comes up in its place in 170 ms |
| The plate of the open session | it glides to the next one; farther than five rows it is there at once |
| An answered card | one line: what was asked, then the decision as a word (Allowed, Always allowed, Denied, Approved), never the sign alone. How it gets there is under Motion |
| The panel | it stands at its place and its edge uncovers it as an island that grows, while the island of the middle gives way (`shell/slide.rs`). When it leaves, the column is gone at once and a rimmed, opaque island shrinks over the middle at the width it had, while the page glides. A second chat still leaves as a solid sheet. Going to another page moves nothing |
| A picture | develops over `DEVELOP` 420 ms, out of the icon that held its place |
| The shelf | opens by the spring with the first file and closes with the last; a tile that comes fades in on its place, one that leaves closes its width, and a new or an empty row glides the height of the shelf. The room of a name is known before the file is read, so nothing moves aside later. The dashed place turns into the tile on its spot, so a drop moves nothing. When a message goes, the tiles stand still and the shelf closes over them, and the same pictures open with the message in the feed |
| A drawing | nodes fade in one after another within `drawing::NODES` 300 ms, lines draw themselves from start to end over `LINES` 340 ms, 540 ms in all, once; with Reduce motion it is simply there. For these 540 ms it asks for frames of its own, because lines that draw themselves would jump at 25 a second; a finished drawing asks for none |
| The agent at work | **light runs through the words of the one line that works**, left to right in 1.4 s with a rest of 0.4 (`motion::LIGHT`, `motion::lit`): grey words, a bright band. Beside it the one eagle of the screen (`size::MARK` 20) shows what is done (`ade_core::Toil`): it **reads** and its look goes line by line, it **writes** and the lines are typed from the crown down, it **thinks** or runs something and a wave of light leaves the eye. One round takes `motion::MARK` 2.4 s. All endless motion shares one clock of 40 ms (`STEP`), so a second has 25 frames at most |
| The end of a turn | the line that worked becomes "Done in 2m 36s" on its place, and the eye of the eagle lights up once, over `PRIDE` 1.4 s |
| The team | agents that start together come `team::APART` 60 ms after each other, the line 130 ms before the words. Tree turns into Time by the spring: names travel, what is in one view only goes in 60 ms and comes after 90. An agent that is done keeps its bright name for `STANDS` 500 ms, then its task goes. A message is a light that runs along the line to the one it is for. Replay turns to Time, its line runs back first, and what is still to come lies there as pale bars |

A tooltip comes only after the pointer moved onto its button (`hints.rs`), and on the first screens a word or a row lights up only after the pointer moved since they came (`hints::Stirred`, `Words::word_once_moved`). A button that appears under a resting pointer says nothing by itself, and a tooltip never covers the sentence it belongs to.

A working pill runs its sign on an entity of its own (`signal::Running`), so the strip does not wake with every step. The proof of a motion is a test, before any film. **Reduce motion** puts every one of these at its end place in one frame and leaves only changes of state: no shimmer, no moving mark, no pouring, no clock; what opens is simply open and the window asks for no frame at all.

## Icons

One outline set, Lucide from the kit: `row_icon` 16 in rows and in the margin, `inline_icon` 14 inside text; quiet by default, full contrast on hover or selection. Every icon that stands for a word is an `emblem`: it has the word as its accessible name and in its tooltip.

- **Roles** (`Role::of(name).icon()`): a planner or orchestrator Route, an implementer Hammer, a reviewer Glasses, a tester FlaskConical, an explorer or researcher Compass, a designer Palette, a writer of docs BookOpen, security Shield, data Database, release and build Package, anyone else Bot. The words that lead to a role are one table in `role.rs`, with a test.
- **Actions** (`marks::tool_icon`, `emblem::deed_icon`): read FileText, edit Pencil, search Search, a command SquareTerminal, git GitBranch, a check ClipboardCheck, a question MessageCircleQuestion. Several joined into one entry take the most telling one: an edit before a command before a read.
- **Acts on a device** (`emblem::device_icon`): power, open, read the screen, tap, type, swipe, picture, and the flag, tick and cross of a verification.
- **The agent** is Usta's own mark, the head of an eagle (`berkut`). There is ONE on a screen, in the line above the message box: turquoise at work (`widgets::toiling_mark`), dim with a lit eye when the turn is done (`widgets::still_mark`). Lists, the header and the margin have none: a list shows a session with a dot or a ring (`signal::mark`). `widgets::brand_mark` is the logo. A Shell session shows `SHELL_ICON`. Never `Sparkle` or `Sparkles`.
- A project shows its stack as the brand's own colour logo, the one exception to "one outline icon set": `brands::stack_mark` without a tile, a `LOGO` 28 px mark in the margin beside a project's title (`ICON_SM` before its path when there is no margin) and a 16 px mark in the project list of the New session dialog. In a list it is grey, 16 px, and takes its colours under the pointer (`sidebar::quiet_logo`: the sidebar, Home, the palette), so a list of projects is not a row of flags; `brands::command_icon` is the single-colour silhouette for a place that takes only a mono `Icon`. Every file is trimmed to its mark, so a logo fills the slot by its larger side; wide wordmarks stay short. The files come from devicon (MIT) and simple-icons (CC0) (`assets/brands/NOTICE.md`); logos that vanish on the dark canvas are recoloured there. A composite stack shows its client first, then the web framework, the server framework, the language; two parts of one kind keep the order of the stack. A project without a stack keeps the outline folder.

## Components

| Need | Use |
| - | - |
| An action | `Words` on the kit's `Button`: `commit(disabled, cx)` for the one primary action, a solid turquoise block, or dim words without a plate while there is nothing to commit; `offered(ink, cx)` for an answer, a neutral block; `control(cx)` for a live control of the composer; `word(ink, cx)` for everything else, a word with room around it; `at_rest(cx)` looks off but stays enabled. Red words destroy. The kit's outline, warning and secondary are not used |
| A word that opens a list | `.opens(cx)`: a quiet chevron close after the word. It must be seen without the pointer |
| An action without a label | `Button::new(id).ghost().icon(..).tooltip(..)` |
| An action that cannot run | `.idle(cx, disabled)` from `widgets::Idle`: text in `fill::off`, no plate, and the tooltip says why. Never `.disabled(..)` alone |
| Order of answers | one row, the primary first at the left edge of the text and the only filled one, the others words with room around them. A button that decides for longer says in its own label for what ("Always allow \"flutter pub add\"", `Asked::lasting`); what does not fit there stands under it as a sentence. Tab follows the same order. The answers of a request stand in one order: Allow, Deny, Reply, then what changes the mode, and what is remembered ("Allow always") last. Deny never moves. While the field of Reply is open, Always allow is off: Shift-Tab from the field leads to Deny, as before. |
| A meant answer | every way to answer a card goes through `SessionView::reply_if_meant` (`cards/rest.rs`). A card takes an answer when it has stood still for `motion::REST` 300 ms, and its answers light up in that time. A click counts when it was pressed on the resting card, did not bring the window forward, and belongs to a series that began on this card; otherwise it only chooses |
| After an answer from the keyboard | the focus goes back to the composer, and that Enter is spent: held, or pressed again within `motion::REST`, it sends nothing until it was let go (`cards/spent.rs`) |
| An answered card | one line: what was asked, then the decision as a word (Allowed, Always allowed, Denied, Approved), never the sign alone |
| Who asks | the agent by its short name in the title ("Builder 2 wants to run a command"), its task under it, the sign of its role in the lane in quiet ink; its kind also in the accessible name of the card |
| A step that runs | no row at first: the status line says it. After `motion::LONG_STEP` 5 s, or while a card waits, it gets its row and keeps it |
| Clocks in the chat | one tick a second (`session/clock.rs`), only while a subagent works beside a waiting card or a step is about to get its row; nothing ticks at rest |
| What moves without end | everything takes one tick, `pulse::in_time(period, draw)`: one timer for the window every `motion::STEP` 40 ms, however many marks and lines move, so ten agents draw no more frames than one. A period is a whole number of steps. The background has no tick of its own (`pulse::go_along`), it is drawn when something else moves. Nothing wakes the window when nobody works or under Reduce motion (`tests/one_tick.rs`). Never `with_animation` for something that repeats |
| An entry of the feed | `entry::line`: `sheet::ENTRY` tall, the sign of its kind in the lane, a label, the target in mono, a quiet note. The hover fill reaches `S2` past the text on both sides. Steps in a row join: "Ran 2 commands, read 7 files", with "1 failed" in red. A step that still runs is only in the thinking line and comes into the feed when it is done |
| What the person said | `type_chapter` behind the grey rule, the time in the margin. Over 180 characters it is set in `type_living`. Files that came with it stand under its words: pictures `shelf::PICTURE` 132 high in one row, everything else as small tiles in the next. Over 14 rows it shows the first 11 and "Show all 301 lines"; over 60 rows it opens in a page of half the window that scrolls inside itself |
| What the agent said | `type_prose`, nothing in the margin: what has no rule beside it is the agent's. A new reply pours in word by word (`motion::WORDS`), the first time only: the whole of it is laid out in its first frame and only the ink comes later, and it is finished at once when the next reply speaks. Cells of a table are 15 / 22 and begin at the top of their row, so the first lines of a row share a baseline |
| Rows that arrive | a row opens and its ink follows, at most three plain rows at a time; subagents come one after another, a card always opens. When more arrive together they are simply there (`session/arrivals.rs`) |
| A subagent | alone it is one line: the icon of its role in the lane, its name in medium, its task in quiet ink with the light running through it while it works, one mark at the right end: a ring works, a dashed ring waits for other agents, a bright dot waits for the person (its card stands under it with the amber), a tick, a red cross, a dash. When it is done, what it came back with stands where its task stood. Steps, time and kind are in the tooltip. A click unfolds its steps and its report |
| The team in the chat | agents that follow each other stand ONCE, as one line: their round signs overlapping, four at most, "4 agents", what came back and what waits, a chevron. No clock and no steps: the line above the message box says what goes on now. A click opens the list in place, one line an agent, an agent of an agent `crew::DEEPER` further in. What the agents wrote to each other is not repeated in the chat, the Team panel has it; only a message that did not arrive is. "Show the team" stands at the end of the line under the pointer or while it is open |
| A count of agents | **An agent in a count is a helper, and the count is of those at work.** Waiting has no number: one or two awaited agents are named, more are "agents". The line of a team in the chat leaves out, in this order, when it does not fit: who waits for others, the names ("7 agents at work"), what is over, the name of the one that failed ("6 at work, 1 failed"). "At work" is never left out while somebody works. A part that does not fit whole is not drawn, in the headline of the panel too, whose room is measured by the words of its buttons. A failure is named in red at the end. When it is not known which helper asks, nobody is guessed: "Explorer needs you. 2 at work". Up to four signs stand before the line: of those who need you, else of those at work, else of those who wait; of everybody once all is over. |
| Pinned tasks | `tasks::checklist`: "3/5" in the lane and the one task at work beside it. A click on the count opens all of them by the spring, one a line, the tick first (`steps::list`) |
| The status line | a `ROW` above the composer that keeps its room when it is empty, so the composer never moves. The one eagle in the margin, then in one phrase what is done now ("Reading split_sheet.dart", "Waiting for 5 agents"; a verb of the craft only when nothing is known) with the light running through it, and the clock of the turn, counted from what the person asked, also across an answered question. After the turn "Done in 2m 36s" stands there until the next message. "Claude Code is starting" and, after 8 s without a sign of life, "still starting" with the seconds, take the same place, and so do Session ended with Resume and the notice below. While the feed is scrolled away from its end, "Latest" stands at the end of this line: nothing floats over the text |
| What an agent asks | `session/cards`: one frame for a permission, a question and a plan: the warm sheet of what waits (`surface::beneath_what_waits`) from the lane to past the measure. Until 0.12.0 an amber rule stood beside it; it is gone. The title says the wish in plain words ("Claude Code wants to run a command"), the subagent's task or the path under it, one amber line per warning, then the request. **Nobody approves what he cannot see:** while a card waits the composer folds to its field and the card takes all the height the feed has (`Held::fit_beside`, from its own measured size). What still does not fit ends with a whole line, a hairline and "Show all 19 lines", which opens the whole text. Then the answers in one row, Reply last. A cut request says how many characters are not shown and offers Show in terminal. Control and bidirectional characters are spelled out (`ade_core::revealed`), never drawn. They are one Tab stop: arrows walk and choose, a number chooses, Enter on a chosen option sends it. A command of one line stands in plain ink without lines around it; code is coloured only from the second line on. The field for words of refusal is folded: "Reply" opens it and takes the keyboard, and words that are folded away are never sent. ⌘⇧A scrolls to the card and puts the keyboard on it, the next press goes to the next card of the session; after an answer the keyboard is back in the message box. A request nobody answered for an hour goes to Claude Code's own dialog: its card keeps the request, loses the field and the answers, says "Moved to the terminal" and offers Answer in terminal; a question does the same. An answered card is one row of the feed; the card of a subagent waits in the main flow and, once answered, goes among the steps of its block |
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
| The history does not open | `fault::alone`: the notice alone in a black window, like a step of the first run, because without the history there is nothing else to show. Nothing is deleted: the old file is kept beside the new one under its day, and a note says its name. When there is a copy from before an update, the second answer to "A newer Usta wrote your session history" is "Use the copy…" instead of "Start a new history": it asks a question whose title is the moment of the copy, with what is in the copy, what is missing there and what stays, and the button "Go back" |
| A long copy | the window stays empty while the history opens; when a copy takes longer than a second, one quiet line in the middle says "Copying your session history" (`home::still_reading`) |
| Session history | one setting in Settings, Usta: the weight of the store at the right, before it in quiet ink what is older than 30 days; the tooltip says that nothing is deleted and what the copies from before updates take |
| Earlier messages | no button, no line and no spinner: they are there before the reader arrives. When they cannot be read, a notice says so once |
| The empty chat | an untouched Claude session asks "What should Claude do first?" (`type_opening`, 20 px in a narrow column) with three quiet lines without rules and signs under it, first tasks that fit the project under it (`first_tasks::examples`), and the message box has the keyboard. Nothing else stands there: what is wrong stands in the notice. A queued first message takes the question away |
| A newer Usta | `release/`: the feather, a cell of the bar, or a door beside the eagle of the strip when the bar is hidden, never amber and never a toast. A click opens the download page and the row goes until the next release; Settings → Usta keeps it. The address is Usta's own, nothing from the answer is opened. Only an installed app asks, once a day, off the main thread, silent without a connection. A final version (`v0.2.0`) is newer than each beta of its number, so its bundle is built without `USTA_BUILD`: the build then is the number itself, and Usta knows that it has the final one |
| About and Report a problem | one dialog (`about/`, `dialogs::tell_with_another_way`): the version as the title, the whole text that will be copied on the inset, then Copy and open GitHub, Copy details. A test holds that no path, name, code or key is in it |
| The plan's limits | The limits, "5h 41%", in a capsule of the strip from 1000 wide and in the overview of Home; the bar says them where the strip has no room and when one is nearly spent; both with their resets in the tooltip. From 80 % a limit gets a line of its own in full ink with its time: "5h 93%, resets 15:45". At 100 % it is quiet again: only time helps, and the chat it stopped says when |
| The queue | quiet lines above the status line under "Queued", each with an X; after a Stop with Send now. Enter always takes the words: while the agent starts, is signed out, waits for a limit or has ended they wait here, and the caption says for what ("goes when Claude Code is ready"). A session that ended without trouble is resumed by the message itself; after a crash or a cut the notice decides, because Continue picks up the old work first. Nothing is ever typed into a terminal that may show a question: not Enter, not Shift-Tab, not a command, and ⌘Enter and Send now are no way around it (`Cockpit::send_block_for` is the one gate). After a message that nobody took, Send again comes only once the person has seen the terminal. The draft and the queue come back with their session after a restart. When they go is in the tooltip of the caption. No box and no icon. Send has a tooltip only when something is written and would wait: "It goes when the agent finishes. ⌘Enter sends it at once". While the agent works Enter queues and ⌘Enter sends at once; the next only after the agent has worked again or 3 s have passed; the goal card notices a queued `/goal` or `/clear` as it goes |
| A question's options | full rows with a hairline between them, the hover fill, the number of the key at the right end; buttons to a screen reader. A click answers; arrows or a number choose, a turquoise tick shows it, Enter sends |
| A check | a green tick or a red cross in the lane and beside the title, the same sign at every size (`status::gate_sign`), then "tests failed" with the last line of the output |
| Earlier prompts | ↑ in an empty composer brings back the previous prompt of the session, more ↑ goes further back, ↓ comes forward and ends on an empty box. Editing the text or moving the cursor gives the arrows back to the text; the command list keeps them while it is open |
| The shelf | `session/shelf`: what goes with the message stands above its words, never as a path in them. A tile of `shelf::TILE` 56: a picture shows itself and nothing else (name, size and kind in the tooltip); a film, a PDF or an office document shows its first page, anything else the icon of its kind, both with the name (the end is always kept) and a quiet line, "CSV · 14 KB". The cross comes under the pointer; ⌫ in an empty message goes to the last tile, ← → walk, ⌫ takes one off, Enter opens it large, Esc goes back. A picture on its way breathes; each promised picture has its own tile, and a message sent meanwhile goes by itself when the last one is here ("Sends when it arrives"); a letter typed after that, a tile taken off or a goal takes it back. What did not come says so in the tile with the way on, its cross always in sight, and "Not sent" when a message was waiting for it. A picture from another app that does not come says "The other app didn't answer", "Save it, then drop the file"; when macOS refuses, "macOS didn't let Usta read it", "Allow it in System Settings" |
| Files over the window | the whole window takes them, and the shelf opens a dashed place in turquoise where they will land: "Drop to add to the message" and what it is. Only over a terminal the terminal takes them and writes their paths. Nothing covers the chat |
| A picture, large | `shelf/large.rs`: over the window, the name and size in its head, ← → through the pictures of the same message, Show in Finder |
| Goal mode | the composer's line stays turquoise, a strip over the field with the target, "Goal" and Cancel; Send becomes Start goal, at rest until something is written and over 4,000 characters. Escape, Cancel or Goal again leave it |
| An active goal | one entry under the tasks: the target in turquoise in the margin, the condition in two lines at most, how long it has run, Status (`/goal`) and Stop goal (`/goal clear`), a hairline under it |
| Home | One sentence says how it stands, bright for what needs the person and quiet for the rest ("Two need you. Three working, one ready."). While somebody asks, **the question is the one large text** (`type_opening`), with who asks above it and the answers under it as rows on `fill::inset`, a number at the right end; nobody asks, and the sentence is large. A number goes to its answer and Enter gives it, a click gives it at once; the chosen one shows a tick, then the next question takes the place. A command is shown up to `home::COMMAND_LINES` 8 lines and is allowed only in the chat: Answer leads there. **Everybody is named once**: who else waits stands below with the question or the command in up to two lines, then "5 more lines" and Answer, and a click opens it in the same place; then who works and what is ready, one line each; the quiet projects are one line, "2 projects ›". Rows come, go and move with the room they take (`home/flow.rs`) |
| Nothing to show | `widgets::empty_state(title, action, cx)`: one short quiet line, and at most one button. No second sentence. An empty chat says one sentence in the middle, with living code on both sides |
| A choice between two to four views | `segmented::segmented(id, segments, selected, pick, cx)`: words on the ground, the chosen one bright on a plate of `fill::hover`, `MD`, as high as the row, that glides to the next choice (until 0.13.0 a 1 px line under it; the pointer lays a fainter plate on the others only), all of one weight so nothing shifts; a `Segment` may carry a count. `segmented_lane` fills the lane of a form, and `Segment::missing(Some(why))` turns a choice off and says why beside its name. It keeps the kit's tab roles and arrow keys |
| A button that answers | `turning::{Deed, Answer, Word}`: Commit, Push, Open PR and Merge say how it goes on their own place, "Commit", "Committing" for at least `STANDS` 500 ms, "Committed" for `ANSWER_STANDS` 1.6 s, then "Commit" again. Only the ending turns. The width is that of the longest word, so nothing beside it moves. A note comes only when it says more than the button, and a failure gives the word back and says what went wrong |
| Figures | `figures::{figures, count, stat, quiet_stat}`: a changed digit rolls in from below when the number grows and from above when it falls, the last digit first, `DIGIT_TURNS` 200 ms. The rest stands. Another session's figures are simply there: the id carries the session |
| The team at work | `team::TeamView`: the same agents twice, **Tree** and **Time**, and Replay beside them. Agents are called by what they are, "Builder 2", "Tester", or by the name the main agent gave them (`crew::Names`). **Tree** says who does what: rows of `team::ROW` 28, a grey line of who called whom, the icon of the role, the name, the task, the time and one sign: a ring works, a dashed ring waits for its own, an amber dot waits for the person, a tick is done, a red cross failed, a quiet dash was stopped by the person or ended without a report. Ink falls with what is left to do: who works is bright with light through the task, who waits or failed has a quiet task, who is done is the name alone. A question or a failure stands whole on a line below. **Time** says when: a bar an agent on one scale from the prompt to now, under a ruler, the name at the start of its bar. Turquoise only for who works (`team::WORKS_SHARE`), grey for who waits (`HELD`), darker for who is done (`DONE`), a red tick where something failed; who asks has the amber dot before the name. The whole task of an agent, what it does or brought back, its last message and its files stand in a plate that comes when the pointer rests on a row for `PLATE_RESTS` 500 ms, over the chat, and never over a card that waits. The tab counts who is at work, in quiet ink; the headline says the same with who needs the person first. When the rows do not fit, the finished ones of one parent fold into "2 done", then the list ends with "4 more", never with a cut row. Under the list the files that two agents changed and the last message, each a line. When all is done the first sentences of the main agent's last words stand on top, six lines at most, because what the person has to decide often stands at their end, without a caption; only when it said nothing after the last report, what the check found, three lines at most. An agent that was called again keeps "2 runs" before its time. No sum of tokens: what Claude Code tells of an agent is the size of its last request, on the page of the agent called context. One request stands beside the chat at a time, the oldest that the chat does not show; the others are told in their rows. Allow stands in the column only for a command that is shown to its end, lies inside the window and has stood still, otherwise only the way to the chat |
| A list row | `surface::list_row(id, selected, window, cx)`: `ROW` 32, `S3` sides, `S2` gap, `MD`, the selected fill or the hover fill fading over `motion::FAST` |
| A status | `signal::mark`, one sign; its word is in the name of the row for the screen reader (`signal::spoken`), and the line under the title says it for the eye; checks are a sign in the margin of the session header (`status::gate_sign`); a pass is not shown while the agent works again, because it reads as "finished" |
| A code block | `code::code_block`: the inset ground, no line around it, `LG`, the language at the top right |
| A diff | `code::code_block` with `detail::diff_lines` in the feed and in requests, `code::diff_cell` in the panel: the same look everywhere. One number column that never runs backwards (`Numbering`): the number of the new line, none on a removed line; a deleted file counts its old lines. It is as wide as the longest number of the file, the sign in a lane of its own (`size::SIGN`) and the 10 % tint across the row, without a stripe at the edge. Side by side, each half has its own number. A long line wraps between words and every further row hangs two columns right of its own start, never left of it; a word breaks only when it does not fit beside that indent, after its punctuation first (`code/wrap.rs`). A hunk is one quiet `ROW_SM` line in the UI font: the function it is in, else "11 unchanged lines", "New file", "Deleted file", and never the raw `@@` |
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
| The tree of commits | One margin of lines, one column of words (`commits/`). **Where I am** is the first row and never scrolls: the sign of a branch, my branch, its arrows, or in quiet words "not on GitHub" while the server does not have it and "on GitHub" once it has all of it (`commits/server.rs`: GitHub, GitLab, Bitbucket, Codeberg and Azure by name, else "the server"; nothing in a repository without one, and nothing when the words do not fit). While something is still to push, "on GitHub" stands once in the tree, on the first commit the server has. My branch is that of the open session, without one the branch checked out in the folder of the project. A click leads to its newest commit, and only that one has the ring; it does not say the name again. **An arrow** speaks of the server only: ↑ to push, ↓ to pull, on every branch with a copy there; what is not merged yet is said in Changes. The copy is the branch of the same name, or the one it follows unless that is somebody else's (a worktree that began at `origin/main` has none). **Which branches** (`ade_git::View`): mine, the one checked out and its copy, those of the agents, first the ones at work, those with a commit of the last 24 hours that nothing drawn holds already, four open lines at most; when none of these has a commit, the branch of the project; a branch just made in the tree has its name there; the rest is one row under the tree, "4 more branches", that brings all of them and folds them again. It is a choice of branches and never of commits: both views are compared with `git log --graph --date-order` of the same branches. **Order** is git's own: what came last is on top and nothing below it moves when a commit comes. **Lanes**: the first one is mine, agents stand next to it; every branch keeps its lane from its tip to where it left; the lanes are laid anew only when a branch is born or others are chosen. Five lanes 10 px apart are drawn. Where more lines run at once, because several branches were merged in one time, they share the fifth, a line of 3 px: it means several. A lane rests a row before another line takes it, so two lines never read as one. The line of a merge runs down to the commit it brought. A line turns once, a corner of 6 px in the row of its commit, and leaves a gap where it passes under another. A branch keeps its line down to the commit it left and turns there, so it is seen where it began; it turns at once only when that would be a fifth line or the commit is more than 60 rows away. **One left edge** for all words, after the lanes the tree has or will have when the agents commit; only with all branches and more than five lanes the words follow the lines. **Ink**: every line is grey, mine bright, the others darker, those of merges darkest; while no session is open, as on Home, mine steps back too. The one colour is turquoise, on the commits an agent of Usta is proven to have made (`commits/makers.rs`) and only while it works: full on my branch, half on the others. A commit of a person never has it. The pointer on a session in the list lights its line. Amber is never here. **A sign** is a full dot when the commit is on the server too, hollow when it is only on this Mac, pale when only the server has it, small for a merge; of a commit that only a tag holds nothing is said about the server. Every sign says in its tooltip what it means. **The words**: the kind (`feat(ui):`) only where there is room for it (`commits::ROOMY`), a merge is "Merge first-day" and not where to. **A time** is said once for all the commits it holds for (now, this hour, 3h, 2d, 12 Dec); the pointer brings it for any row. A tip has a second line with its names: worktrees, branches, tags. The author and the whole subject are in the tooltip. Under the last row stands why a history does not go on: older commits are not on this Mac (a shallow copy), are not shown (more than 200,000) or cannot be read |
| A new commit | comes in as one, sign and words together, on top of rows that glide down with it over `ROOM` 300 ms; nothing jumps sideways. More than five at once, a history that was rewritten, another choice of branches and a tree that is scrolled away change without motion, and what was in sight stays in sight |
| A commit | `commits::Reader`: the words, who and when, the session that made it, then its files in the look of Changes, only to read: no Stage, no Discard, no Viewed. Icons in its head copy the hash, open it on GitHub (only when it is there), make a branch or a session from it. It takes the place of the side panel; when three columns do not fit, it takes the middle and the tree stays. Nothing in the tree or here moves a branch or a file |
| A notification | `toasts::push(Toast::info / warning / error(..))`: a column at the top centre of the middle column, `S2` under its head, with `S2` between cards, newest first, three at most; one opens its room and leaves without a jump of the others, and news with the same key take the same place. It never covers the panel or the header's buttons. A note about a session is not toasted on Home or while the sidebar is in sight, because its row and the counter already say it. `LG`, popover ground, a hairline; the tone's icon on the title's line, the title in body 500, the message in meta (body when there is no title), a close button. Info leaves by itself after 6 s, a note about a session (`about_session`) after 10 s, since the sidebar and the counter still say it; an error stays until closed. A failure that would otherwise only reach the log (hooks not installed or removed, history not read, a touch lost on the way to the device) is an error toast that says what to do, with a key so it never piles up; the same touch failure is said once. A toast about a session goes when that session is opened, no longer waits or leaves Usta, and an open session gets none (`toasts::of_session` is its key). Whatever floats keeps the click it gets: a toast, the jump button and a pinned head take `block_mouse_except_scroll`, so the wheel still scrolls the feed; the command list and an open context menu take `occlude`. OS notices still go through the kit with `NotificationDelivery::System` |
| The git note | what a git action said, above the footer, in meta with a close button. What only tells goes after 10 s; a failure and an Undo stay. After a discard or a hunk revert it also has Undo as a word, which puts the text and its staging back; if the file changed since, nothing is touched and a toast says where the old text is kept |
| The person's pages | Settings, the project page, dialogs, the palette, Changes, the terminal and the refusal window stand on the leaf of Home; their parts live in `page.rs`, `folio.rs` and `dialogs.rs` |
| A dialog | `dialogs::form` for a form (`DIALOG_WIDTH` 520) and `dialogs::ask(Question { .. }, window, cx, answered)` for a question (`ALERT_WIDTH` 420): popover surface, `LG`, no X. It fades in and out where it stands and never slides. The answer is the one solid button at the left edge of the text, a red tint when it destroys; Cancel is a word at the end of the line (`folio::parted`). The title names the decision, the button names the result ("Discard changes", "Quit Usta"). `dialogs::ask_for_name` is the same question with a field, for a new name. A question opens with the focus on its answer (or in its field), so the ring shows what Enter does, and Enter on Cancel cancels. While a dialog is open, the window's own keys wait (`shortcuts::on`). A dialog with a form sets `on_ok`, because Enter anywhere in it but on a list button (which opens its list) or a segment is Confirm; the button that commits has the focus when the dialog opens. While its work runs, `on_cancel` returns false, so it cannot be left halfway. A question with two ways to say yes is `dialogs::decide(Decision { title, answer, grave }, body, …)`: the kind one is the solid button, the grave one a red word beside it, Cancel stays at the end of the line; the body may hold a list. Delete and Remove project say that a copy from before an update keeps the history until newer copies replace it |
| A list in a question | rows of `ROW_SM` (`project/left_behind.rs`): the name in body, the folder or the count of files in meta, the size at the right end. Six and a half rows show, so one sees that it goes on; the list is then a stop of the keyboard and ↑ ↓ roll it. Files that look private stand first |
| A worktree with files of its own | on the Worktrees tab "320 files only here" is the state of a free worktree, and Remove… beside it opens the question. What was moved out stands under Moved out as long as it exists |
| The question of the Mac | at a logout, restart or shutdown it names who stops and when, "3 sessions stop when you log out" (an agent is a helper inside a session), under it what is saved, and the red answer says both acts, "Stop and log out". A question nobody called for in this window has the keyboard on Cancel, so an Enter meant for a message stops nobody. A merge, a commit and a push are work too: when nothing but git is at work, 3 s pass first without a word, and the question goes by itself when git has ended. A push has words of its own: it does not stay half done, it does not arrive |
| A page | `page::opening`, then `page::section(leaf, title, rows, cx)`: the name of a section in the margin, one column of rows (`page::setting`, `page::entry`) with a hairline under each, the control at the right end. A setting is one line of `ROW_TWO`; its `page::Aside` holds a tooltip and, only where one would regret not knowing, a line of at most six words under the name. Under 760 px the names go above. A field is a line to write on (`folio::blank`), its label in the margin (`page::field`); the line is turquoise while it has the keyboard |
| The project page | the logo in the margin, the name, the path under the home folder as `~` cut in its middle, then Run (in the latest session of the project) and New session at the end of the title. One solid button at a time: New session is a word while the open tab has its own step (Approve, Save, Import). Commands and checks that wait for an approval have the amber rule (`folio::slip`); approved checks are one line with Turn off |
| The New session dialog | the page in small: labels in a margin of `measure::LABEL` 84, one row for each choice (`folio::labelled`): Project, Runs in where the project is a repository with a commit, with Branch and Setup under it for a new worktree (a free branch, `task/dec-24-3f9a`, the day and four letters of the session, stands there as a hint and is taken when nobody writes another; if somebody took it meanwhile, the session gets the next free one, never theirs; each project opens with the place its last session was started in), then the agent and its choices as one line ("Claude Code · Opus · High · Auto") that unfolds into Agent, Model, Effort, Permissions and Orchestrator and stays as it was left. What is missing stands under them with its own button (`readiness/mend.rs`); that button is then the primary one and Start reads Start anyway, or rests when there is no Claude Code to start. On a project page the dialog opens with that project. The first row is the task, `folio::lines`, a field that grows to six lines over the usual line of a field, with "What should Claude do?" as its hint. It has the keyboard when the dialog opens, unless something has to be repaired first. Enter starts, ⇧Enter makes a new line. It is there for Claude only: Usta writes nothing into Codex or a shell, and says below the agent that a written task is kept. The line of a field with the keyboard is `foreground` in every form (`folio`), not `ring`: turquoise is left to the one primary action. The answers of the New session dialog stand in its foot and never scroll away; the rows above them scroll when the window is too low. While a form waits for its own action, its rows rest at `share::RESTS` and take no pointer. |
| The Changes tab | files edge to edge on the ground. The head of a file is `ROW_XL`: the name whole in body 500, the folder after it in meta and cut from its start, `staged` in meta, the figures, a box for Viewed (its name is in the tooltip), then ⋯ with Stage and Discard changes…. A name longer than its room is cut in the middle, and the tooltip has the whole path. The head of the file being read stays pinned to the top. A file marked Viewed folds and goes quiet. What cannot be shown says so in one line (binary, over 1 MB, moved from). A hunk's undo is a quiet icon at the end of its line. The footer is one block: the standing with a dot, "2 of 4 viewed" once a file is marked, the figures (the tab has the count of files) and the layout switch, which is there only when the window has room for `measure::SPLIT` 720 beside the chat: two columns widen the panel to it, one column gives the room back, and a panel made narrower reads in one column; the commit message; the branch at the left and Merge · Open PR · Commit at the right. Without a repository the footer is one line that says so, with Set up git. While a large folder is read it says Reading the folder… |
| The command palette | `PALETTE_WIDTH` 640 on the popover ground, so the chosen row stands out; sessions that need you first, each with its mark, its project and, when it waits, failed or is ready, its state at the right (`LANE_STATE`), projects with their grey logo and folder, commands with their key caps (the first key a command has). **The palette** finds in this order: the whole name, its start, the start of a word in it, the middle, a word that belongs to it. Words may come in any order, ё is е. The section with the best hit stands first. Earlier is ranked like the others, but when it arrives while something is typed already it stands last until the next letter, so no row moves under the hand. A command has the names people use beside its own: "Коммит" for Commit, "Мерж" for Merge. Nothing found says what was typed: "Nothing with “word”". **At rest** the palette shows who waits, three sessions more, three projects and then the commands, so one sees that there are commands. The open session is not listed, the folder of a project only when two have one name. Commit says how many files go in. **A step from the palette** (Commit, Push, Open PR, Merge, End session) belongs to the session it was offered for. End session always asks from here, because one letter too few could have chosen it. Commits has the sign of a tree (`GitGraph`), so it does not look like Commit |
| Text in a row | a name, a path, a command, an output line or a label from outside never pushes its row: it gets `min_w_0().truncate()` (or wraps with `min_w_0()` in a card), and what must stay whole beside it is `flex_none`. A name beside other meta also gets a `max_w` (`width::NAME`, a terminal tab `width::FIELD`, a command row's note `width::NOTE`). A button with outside text (the project picker, Set a dev command) may shrink (`flex_shrink_1().min_w_0()`): the kit ellipsizes its label. Quiet diff figures over 999 read 1.2k |
| The git actions of a session | Merge · Open PR as words, Commit as the block. Without a message of the person the commit is named after the first task since the last commit that changed files (`Cockpit::commit_subject`), which stands in the field as its hint; a line that holds a key, a password, an address, a path or a hidden character names nothing (`git/stays_here.rs`), nor does a "yes" or the title the person gave the session, and the field asks for a message; it asks too while the agent works, when another session works in the folder or left something uncommitted there, and while a file that looks private is in the list (`ade_git::is_private`). A commit takes the files of the list as they were read (`ade_git::commit_seen`), its tooltip counts them, and what came or changed after that stays out: "Committed as 1a2b3c4 without .env, it changed since you looked"; then the block is neutral, and solid once the field has the keyboard or a word, so there is never a second solid button beside Send. Enter in the field commits, Esc goes back to the message box. Open PR rests until the branch has a commit of its own. On the base branch Open PR is Push; without a server it is Push…, which asks for an address first, so there is no dead button; it is at rest until a commit was made since Usta looks. All of them stand at the right edge, the same in every place; not shown where there is no repository |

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
| ⌘K, ⌘⇧P, ⌘P, ⌘⇧F | Command palette (sessions, projects, commands, the steps of a session) | Linear and Zed, VS Code, Cursor |
| ⌘1 … ⌘9 | The first to ninth session in the order of the strip | browser and editor tabs |
| ⌃Tab, ⌘⇧] / ⌃⇧Tab, ⌘⇧[ | Next / previous session | browsers, VS Code |
| ⌘⇧A | Next session that needs you, with the keyboard on its open request | Usta |
| ⌘+, ⌘−, ⌘0 | The size of the text | browsers, VS Code |
| ⌘B | The list of projects | VS Code, Cursor, Zed |
| ⌘F, ⌘G | Find in the conversation, the next place | every editor |
| ⌘Enter | A message into the turn that runs; plain Enter puts it into the queue | Usta |
| ⌘D, F4 | Speak into the field that has the keyboard, from elsewhere into the message; once more ends it. In the text of the code editor ⌘D chooses the next same word | Usta |
| ⌘J | The side panel, on Home the overview | VS Code, Cursor |
| ⌘⇧G, ⌘⇧V | Changes with the keyboard in the commit message when there is something to commit, Preview | VS Code's source control |
| ⌘⇧D | The device board: the run of this session if one goes, else a new one | Usta |
| ⌘⇧T | The team of this session | Usta |
| ⌃\`, ⌃⇧\` | The terminal, a new terminal tab | VS Code |
| ⌘R, ⌘. | Run the project (sets it up first when there is no approved command), stop it | Xcode |
| ⌘L | Write to the agent | Cursor, VS Code chat |
| ⌘U, ⌘V | Add files; paste a picture or files into the message | Claude, Slack |
| ⌘⇧M, ⌘⇧I, ⌘⇧E | Permission mode, model, effort | Claude Code desktop |
| ⌘N, ⌘O, ⌘,, ⌘⇧H, ⌘Q | New session, add project, Settings, Home, quit | macOS |
| ⌘H, ⌥⌘H, ⌘M, ⌘W | Hide, hide the others, minimise, close the window (it asks what quitting asks, and so does Quit in the Dock). The keys are in the menu bar only | macOS |

The menu bar is `shortcuts::menus`: Usta, Edit (the fields' own actions, which the terminal takes too for Copy and Paste), View, Session, Window and Help.

Keys that a terminal program needs (Ctrl+R, F-keys) are left to the terminal.

### Without a mouse

Every place is reached with Tab, in the order it is read: Home, the feather where it is, Projects, the pills (one stop), `+`, `N need you`, the limits, the search, the panel; then the page; then the panel. A list of any length is one stop (`focus::Walk`): ↑ ↓ Home End walk it, Enter or Space does what a click does, and the row the keyboard is on is scrolled into view.

| Where | Also |
| - | - |
| The pills | ← → Home End walk them, Enter opens, ⇧F10 opens the menu |
| The list of projects | ⌘B gives it the keyboard and Escape gives it back; Tab stays in it while it is open. It begins at the open session; → and ← unfold and fold a group or Earlier, ← on a session goes to its group; Tab goes on to the row's ⋯, ⇧F10 opens the menu at once |
| Home | ← → go from lane to lane; the command island comes after the lanes, and a letter typed on it opens the palette. The answers of the open question are stops: ↑ ↓ and the numbers walk them, Enter gives one; then one walk goes through everybody else, and Tab goes on to a row's button and its ⋯ |
| The feed | it begins at the last row in sight and stops at what opens: rows, blocks of subagents, their steps, long prompts. → opens, ← closes or goes back to the block, Page Up and Page Down scroll, Esc returns to the message box |
| Changes | it stops at the head of every file and at every line. Enter on a head marks it Viewed, → opens it again, ← goes from a line to its file; Enter on a line opens its comment, Esc there returns to the line. Tab goes on to Viewed, ⋯ and the undo of that file only |
| The device board | the steps are one stop. Enter opens a step, ← → move the lanes sideways |
| The tree of commits | Commits in the palette and in the View menu brings its tab with the keyboard on it and puts it away again. It is one stop: ↑ ↓ Home End Page Up Page Down walk it, Enter opens the commit, Esc closes it, and once more goes to the message box. The rows above and below it are stops of their own |
| A commit | ↑ ↓ Page Up Page Down scroll it, Esc closes it |
| A drawing | it is a stop of the feed: Enter opens it large, there `+` `−` `0` zoom and the arrows move |
| A card that asks | ⌘⇧A scrolls to it and puts the keyboard on it, Tab goes to the first answer; "What an agent asks" has the rest |
| A notice above the message box | ⇧Tab from the box goes to its answers. Answer in terminal gives the terminal the keyboard, and the box gets it back when the question is over, but only from that terminal: a keyboard that is somewhere else stays there |

A click on a row never takes the keyboard from where it was, so typing goes on in the message box. A chat that comes into view while nobody has the keyboard gives it to its message box, also after a start in a new worktree.

## Words

Every word a person reads comes from one catalogue, the crate `ade-words`: `words/<area>.toml` holds English and Russian side by side, `words/kk/<area>.toml` holds Kazakh by the same keys. A view writes `say::area::key()` with `use ade_words as say;`.

- A sentence with values declares them, `with = ["name", "n: count"]`, and is called `say::area::key(name, n)`. A number beside a noun is `count` and has its forms: `one`, `other` in English, `one`, `few`, `many` in Russian. One sentence holds one number.
- Never build a sentence from pieces and never inflect what is put in: "в проекте {name}", not "в {name}е".
- The Russian voice: the agent is "он" and has verbs ("Читает split.rs"), a button is an infinitive ("Разрешить"), a place is a noun ("Правки"), "вы" is small, no "пожалуйста", no "успешно", no exclamation mark. `voice::the_voice_holds` keeps it for every key.
- Kazakh is a flat file, `key = "…"`. A key that is not there is said in English and turns `kazakh::what_is_not_said_in_kazakh_is_counted` red: a new phrase brings its Kazakh with it. A key that is gone from `words/<area>.toml` and still stands in `words/kk/` stops the build. A noun after a number stays single ("5 агент"), so a counted phrase is one text; `one` and `other` are written only where the rest of the sentence changes. An ending never touches a value: a noun stands behind it ("{file} файлын өзгерткісі"), or the verb comes first with a colon ("Оқып жатыр: {file}"). A phrase may be longer than the longer of English and Russian by a tenth and five letters, and by one noun more where it holds a value.
- `KAZAKH_IS_READY` in `ade-words/src/tongue.rs` is the one switch, on since 0.7.0: a phrase without its Kazakh is a red test. Turned off, Usta does not offer Kazakh in Settings, does not take it from macOS, and the bundle does not name it.
- An `ElementId` never comes from a shown word: `page::setting` takes the word as a function and names the row by its English text.

- The words of `fault/` come from the catalogue (`words/fault.toml`, `common.toml`, `count.toml`), English and Russian. A fault keeps the way to say its headline and advice (`fault::Phrase`), not the text, so it follows a change of language. `Fault::new(name, sign, headline, advice)` takes a function of the catalogue without its brackets, `say::fault::xcode_is_not_on`, or a closure where the sentence has values: `move || say::fault::line_of_settings(line)`.
- `Fault::headline()` and `advice()` give a `String`.
- What the button asks of the agent stays English and lives in `fault/git/asks.rs`, the report for GitHub too.
- The rules of a fault (a headline of 48 letters at most, an advice of 90) are held in both languages by `fault::rules::hold_for`.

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

## Home, since 0.6.0

- Home is a sheet with sections: the sentence, the question, who else waits, Working, Ready, At rest, quiet projects. A section is its name in `type_caption` over a hairline, 36 above it; an empty one is not there; after six rows "4 more" unfolds the rest.
- The sentence: bright what waits, quiet what works and what is ready; one ready session is named when the whole sentence stands in one line, else it is counted: "One ready." "Nothing is running." when there is nothing.
- A row is 44 high: sign, short name 232, the step of the plan (or the first words of the request), segments 16 × 2 and `3/5`, the change, the time. More than eight steps, or too little room for the step: only `3/12`. Narrower than 760: name over text, 52 high, no segments.
- One or two who wait are told whole: the wish, two lines of the command, Answer. With three and more each takes one row.
- "At rest" holds what neither works nor is ready: answered, stopped, not started.
- "Open the chat" stands at the end of the line with the name of who asks. (Since 0.13.0 a session is an island in a lane, see there.)
- Toasts stand at the bottom on Home, at the top elsewhere.
- State 26 of the row (steps are left after a change) has the check of "Ready", not the quiet one.

## A request, since 0.6.0

- **A request that cannot be undone:** the consequence in `foreground` under the title, its first sentence medium; Allow neutral (`offered`), then Deny and Reply. There is no Always allow. The keyboard goes to Deny.
- **A request that leaves the Mac or changes it** has the same line and the usual buttons.
- The lasting answer says all of itself: "Allow edits for this session", "Approve and edit without asking". A line under the buttons stands only when the rule is too long for a button.
- What may happen and is not the point of the request stands in the muted ink ("A package may run its own scripts.").
- The path of a plan is in the tooltip of its title.
- Buttons that go to the next line start on the edge of the text (`press::TIGHT` hangs to the left).
- The Team tab has no number while it is open, the line under it says the same in words.
- Amber is only the warmth of the card's sheet (until 0.12.0 a rule at its left). A note on a card ("Runs outside the sandbox") is `foreground` with a quiet sign.
- **A number answers a question at once**, when the keyboard is on the card, the card has rested and the key is not held. A number never allows a request. Arrows still choose, Enter sends what is chosen.
- A long plan ends on a whole line: the line that does not fit is not drawn by half.

## Looks

- Black is the look of Usta; the five others are drawn on their own, none is Black turned over. All are flat: no shadow, no glow, no gradient. Each has its glass: `black.toml` and `light.toml` write `[glass]`, the other four and a theme of one's own get theirs by one rule from their ground (`look/material.rs`).
- A colour is a role of `look/`, never a value in a view. A new look is one file in `crates/ade-ui/src/look/ready/`, and the tests in `contrast.rs` say whether it can be read: words 4.5:1, signs 3:1, High contrast 7:1.
- Kiiz is felt: warm paper, words of the code in madder, indigo and grass. Dala is the steppe at night: blue ground, warm ink. Neither carries an ornament.
- In a light look amber is a dot and a line, never a word.

## Since 0.6.1

- Settings, Look: a row "Language" under "Text size", the names of tongues are in their own tongue.
- `Words::bright` is a new role of a button: the ground is the ink of the text, its words are the page. It is the one action of the update, so that neither turquoise nor amber speaks for it. `Weight::Bright` is the same in a dialog (`dialogs::propose`).
- The row is 52 high and 84 with the button on a storey of its own when the sidebar is narrower than 240 (`tokens/feather.rs`). An action that is not the main one (Cancel, Now, Details) is a quiet word.
- A reason is told in the tooltip and in the window of the version, never in a toast.
- The window of a version shows plain words from the release, without links or markup.
- `FALL` is the one motion outside the common spring, 1.2 s, once for a version.
- The feather uses the ink of the text and `fill::idle`, what is not here yet the outline of a drawing (`drawn.edge`). Neither turquoise nor amber.
- Usta → About Usta opens the wing (720 wide), Help → Report a Problem the details as before.
- The wing has no motion. Chosen in the ink of the text, the others in `fill::idle` and `fill::off`.
- A row of a talk has two lines: the name with project and age, beneath it the excerpt, quiet, with what was found in the bright ink. "Archived" stands before the age.
- The found line in the chat stands on `fill::hover` for 1.2 s and goes in 120 ms; with Reduce motion it goes at once.
- Nothing on the screen yet.
- "While you were away" stands between the question and Working, with the length of the absence at its end; what failed comes first and stands only here, though it counts among what needs you.
- The question of a command: the wish, what follows from it, the command, then Allow, Deny and "Open the chat". Allow is the one turquoise action of the page. After the answer "Allowed" or "Denied" stands in their place for a moment.
- "Always allow" is not on Home.
- **The proof of a turn** stands under "Done in", `type_body`, its sign in the margin: a green check proven, an empty square not checked, a dash could not check, a red cross failed. It is there while the session rests and goes with the next request.
- "passed" stands only beside the name of what passed and is never the first word of a line about something that did not.
- **Five states of the agent** (`berkut`, 2.4 s a round, `motion::MARK`): reads, writes, thinks, checks, waits for you. An old state goes in 60 ms, the new one comes in 120, and never sooner than 400 ms after the last one. The head keeps its place and its size.
- **In a list** the signs do not move (`berkut::small_sign`, `size::DOT`): two lines reads, a slanted stroke writes, three dots thinks, an empty square checks, a full circle waits for you. A ring stays for a session that waits for its agents, a quiet ring for a silent or a starting one.
- **Reduce motion**: all lines lit, half the head written, the thought in its middle, the border with its fill, the eye open.
- The sign of a note stands where the number of the step is, only under the pointer. The text does not move and is never covered.
- While something is written, Keep planning is the filled button and both approvals are shut: an approval cannot carry words, and they would be lost.
- An empty note leaves with Escape, or when another one opens. A note with words stays.

## Since 0.6.2

- The active column has a line of the text's ink under its head and a bright title; the quiet one a hairline, muted words and one line in place of the message box. No turquoise and no amber for it.
- **The foot of Changes** has one main button. It is filled while the session rests, neutral while the agent works or a card waits. The field of the message is there only when there are files.
- When there is no next step and one thing to offer, it stands as a word in place of the dots.
- With nothing to do the foot is one line of 44.
- **One filled button.** The order is: a card, a repair in the notice, Send, Add to message, the next step of git. Whoever does not lead is the neutral block (`offered`), never smaller and never elsewhere.
- **The panel's own window** has at the right of its tabs the name of its session in the caption size, a pin and the way back.
- **The victory.** Five feathers open to the left of the eagle in the margin of the state line, 1.2 s in all. Nothing moves, nothing is covered, nothing is clicked. With Reduce Motion only the words change.
- Settings, Look: "Theme" lists the ready themes and then your own, under it "Themes of your own" with "Save as file…" and "Add theme…", then "Accent".
- Density has three steps and touches only `ROW_SM`, `ROW`, `ROW_LG`, `ROW_TWO`, `ENTRY`, `CODE_LINE`, `PROSE_LINE`, `sheet::half` and `sheet::chapter`.
- Preview of a worktree at rest: "Not running" / "This worktree has a page of its own, on port 42010." / Run. The project folder keeps "The app is not running".
- "Starting…", with the seconds after 3 s, for up to a minute while the server is silent. After that the address and "Open in browser", as before.
- The place of the page (`localhost:42010`) stands beside the command in the strip of a worktree. "Port 42010 is taken by another program, so the page is on 42020." is a quiet line under the strip, without a button.
- The component of `session/notice`, with a quiet sign (`FileLock`). A notice about the agent itself goes first; the files wait under it.
- Page of the project, Worktrees: "Files that go along" with "Listed in .worktreeinclude" or the names and "Bring them along". Without such files the row is not there.
- Words that were not in the design: "Some files stayed in the project", "Got it", "These stay in the project: …", "… could not be brought along."

- "Switch to Auto" is the last and a quiet word of a card, after Reply, with what it means in its tooltip. In a narrow card it takes the second line.

## Since 0.7.0

- **A PR in the foot of Changes**: a sign, the line, under it the reason when something is missing. Amber stands only at a failed check, a conflict and asked changes; the green tick only at "all checks passed" and "merged". Without a connection the last line stands grey with its time.
- While there are edits, commits to push or newer commits on the server, the PR is one quiet line above them.
- Words that look like a key are named before everybody sees them, and the button says Open anyway.
- `Sign::GoesThere` is a quiet dot: something works, but not here.
- Foreign text in the form stands behind a hairline on the left, six lines of it, with the name of its author and `outside`.
- From an issue… under the empty Task lists the open issues assigned to you; the last row searches all of them on the server. Arrows walk, Enter takes, Escape goes back to the form.
- The question of a merge stands in the place of the foot, not in a dialog; Escape takes it back. With a failed check that is not required the button is neutral, and Enter means Cancel.
- After a refusal the button rests for a second (`waits::AFTER_A_REFUSAL`), so that the second click of a double click meets nothing.
- The word of the button turns from Merge to Merging and Merged like Commit and Push (`Act::MergePr`); a refusal puts the button back at once, so that its reason is read first.
- `size::CHECK` is the height of a row of a check, `layout::{PR_TITLE_LINES, COMMENT_LINES}` cut a title and a comment.
- Someone outside of the repository is called `outside` beside the name, and hidden text that was removed is told under the comment.
- A card of the guard is the usual card without "Always allow", with Allow neutral and one quiet line in Auto: "Usta asks about this in Auto too".
- The card of such a request has the usual title, one line "This session has text by devon." and a quiet "Stop asking here…" after "Reply". No line about Auto: the reason is already said.
- A wait that shows no progress of its own is counted (`0:42`, tabular figures) beside its sentence. From 90 s on a second, quiet line offers another way.
- A hint is a line of `meta` in muted ink with a hand before it and a cross behind it, in the layout and never over it. It is neither turquoise nor amber. It comes in 160 ms and folds with the one motion.
- Settings → Shortcuts is one column with a search by name and by keys. The keys of a row are its button, the whole list is one Tab stop with ↑ ↓ inside. While it records, the ring stands around "Press new keys. Esc cancels, ⌫ removes."; Tab leaves. A changed row has a small dot and "Usual" under the pointer or the keyboard.
- Refused with one sentence and no colour: a bare letter, what macOS keeps, what text fields need, whatever a terminal takes (⌥ with anything, ⌃ with anything but Tab, `` ` ``, 0, 1 and 9), ⌘⏎ and ⌘2 … ⌘9.
- The command that lost its key is lit for a second and fades. Reduce motion: no light.
- The main window never leaves the keyboard on what is gone: when the element that held it leaves (⌘, from a chat), the page takes it (`Shell::keeps_the_keyboard`), and Tab goes on from there. The panel in a window of its own did this already.
- The strip of the demo has a line for every act and stays at the bottom of the window. After the commit it holds the one turquoise action, "Try it on your project", and the quiet "Watch again".
- The demo leads to the next place only while the person stands where it left them. The Terminal tab is not there in the demo.
- The dialog has one turquoise action, "Copy and open GitHub". The block that goes with the words is the code inset, whole or scrolled, never folded. A line that looks like a key is warned about in plain ink and not forbidden.
- **A log of a server**: a row under "On servers" with the command as its quiet word while it runs. "Errors" is open first. A group is `×14`, the line in mono, the time at the end; one example opens under it on the inset ground.
- **A service**: `ROW_XL`, a sign, the name in 104, the state in quiet ink, the port, one word for the act, ⋯ under the pointer. Green dot up, ring starting, red cross failed, unhealthy or restarting, empty circle stopped, dash paused. A service without a health check is "running", never "healthy".
- **What stands in the way of a service** is said under its row: the fact in medium, the way out in quiet ink.
- **The question about a file** is a card under the list, its button neutral: "Allow and start", then "Open the file".
- A phone that gives its place to another stays inside the new room from the first frame (`Laid::within`).

- **The status bar** (`bar/`, `tokens/bar.rs`): 24 high with its hairline, the ground of the page, `type_meta` in quiet ink with tabular figures, 12 at the edges, 8 on both sides of a cell, no dividers. Two groups with at least 24 between them.
- Bright is only what waits for the person, what failed and what has just changed (600 ms, then it fades). The one amber dot stands before "1 needs you", and only when somebody else than the open chat waits: the card in the chat has its own amber. Red is only a cross. There is no green and no turquoise in the bar.
- A cell comes and goes by its width on the common spring, its words follow after 90 ms. Another chat, another page and another width of the window move nothing.
- Figures roll (`figures`), a changed word comes from 4 px below on its place. "3 files" becoming "5 files" is a figure, not a changed word.
- The order in which cells leave is `Turn`. The branch gives its letters down to 160 before the first cell leaves and down to 72 only when nothing else can leave; its arrows are never cut.
- A popover of a cell is 320 wide, 8 above the bar, on its cell, without a cross; Esc or a click beside it closes it. Only a fault of the app, the checks and the context have one, every other cell leads to its place.
- The foot of the sidebar, the strip of faults over the bottom and "2 need you" in the head of the sidebar are gone while the bar is there.

- **The road** (`panel/changes/road/`, `tokens/road.rs`): one line, "Commit, Push, PR, Merged", over the heading of Changes. What is passed is a dot of 8 in `ink.text`, where one stands a ring of 10 in `accent.mark`, what is ahead a dot of 6 in `ink.off`. The line fills with the spring, the ring comes with the words. A failed check, a conflict or asked changes hold the road at the PR: that stop is amber, there is no ring, and the line of the foot has no dot of its own. Without a server there is only as much of the road as can be walked, one stop is no line.
- **The heading says where one stands, in one voice**: Ready to commit, Committed, Pushed, PR 42 is open, Merged into main (`type_heading`, the last one `type_display`). It never repeats the name of the session. When the tests failed they are the heading, because nothing is ready then.
- The road stands while the agent rests. When the agent is done it opens over the files by the spring; at work there are only the files.
- **One button on one place**: `ROW_XL` high, as wide as the panel, 20 from every edge, the dots beside it. The beginning of a word stands while the word is the same (`turning/word.rs`), the answer stands whole for 0.6 s (`DONE_STANDS`), and the head of the sheet and the road say Merged only when the button does. Then it turns straight into the next step: Committed into Push, Merged into End session. When nothing is left to do, the foot folds away.
- **A commit takes the diff with it** (`parting.rs`): the diff stands while the button says Committing. With Committed its lines go in 60 ms, the list of its files goes down into the foot as one until 360, and the commit comes in their place after 180.
- The commit is filled as soon as the agent rests and a message is offered; it no longer waits for a word of the person.
- The list of files is there from four files on, its names on the edge of the text, without a caption up to twelve. All figures and signs of a row end at the 20 of the button (`space::GLYPH` is the air around the glyph of an icon button).
- A click in the list glides to the file (430 ms); farther than two heights of the panel it is there at once. Its head is lit for 1.2 s when it was far or when the list ends before it reaches the top. Viewed folds the file over 360 ms. A new file opens its place, more than three at once are simply there.
- Another tab of the panel comes over 170 ms from 4 px below, the old one is cut in the same frame. Opening the panel or another session moves nothing.
- **A merge** draws its bend from the branch to my line over 340 ms, its dot comes at 260.

- **The first message of a chat** stands where it will be told from the moment it was given: `type_chapter`, the hour and the rule in the margin, `gap_after(None)` 24 under the head. Under it one line of `ROW_SM` in `type_meta`, muted: when it goes, and a cross in `fill::at_rest` that takes it back. When the agent has it, only this line goes, over `WORDS_GO`. The other messages wait above the message box as before.
- **The one flight.** A task that is a chapter flies from the field of New session to its place in the chat over `OPENS` on the common spring, in the face it will have there, above the scrim. The hour and the rule come with the words of an opening (90, 170). No flight for a task with files, a long one, from the palette, or under Reduce motion.
- **A card that comes** and the text above it are one movement: they begin and end together.
- **The line cut by the top edge** goes over 60 ms while the feed moves; a feed that is found cut is covered at once.
- **The choice under the message box**: `Opus · High · Auto` in muted ink with a chevron, cut at its end when it has no room. Its window is `width::CHOICES` 464, three rows of `ROW_LG`, the names in a lane of 84. What cannot be chosen now rests at `share::RESTS`, and one line below says why.
- **A check in the feed** is a sentence in `type_body`: muted when it passed, `foreground` when it failed, then its first trouble in `fill::idle`. A name that is not a word of Usta stays as it is: "lint passed".
- **A page of the person** has the left edge of Home and is `leaf::LINE` 720 wide. A section: its name in `type_caption` over a hairline, `SECTION` 36 above it, rows of at least `ROW_XL` 40 without lines. A field has its name above it. The wide margin of 132 is gone; the sign of a project stands before its name.
- **An opened decision** is its words, at most `sheet::MEASURE` wide, and its three acts in one row.
- **Usage** opens with its sum in `type_display`, the biggest project after it in muted ink. Only projects have bars; the share is in the tooltip of a row.
- **A dialog**: 24 at the sides, the title at its left edge, labels in a lane of 84 on the same edge, fields from 124. The answers begin at the left edge: the main one, then words, Cancel last beside them.
- **One agent at a device** wears the turquoise sign of the session. As soon as a second one comes, each has the shape and the colour of its own, until both have left.
- **The ring** is `focus_visible`: only while the keyboard is used.
- The head of the chat says the project and its copy; two chats side by side keep the branch. The context and the proof of a turn are told by the bar at the bottom of the window.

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

- A row of Home gets a new fact through `Shown` and a line in the table of `home/tests/still.rs`; it never reads the cockpit while it is drawn. Home itself is never kept whole: inside a kept view that is drawn, nothing kept is replayed (`gpui` 0.3.0, `view.rs`, `refreshing`).

- A schedule is a line of the queue with a small grey switch in the margin instead of a number. The next run stands in the column of the reason, how often it comes behind it. Off, the name is quiet and the line says what it was.
- Four schedules at once, the rest folds.
- In the form "On a schedule" puts the days and the hour in the same row and takes the row Where away: every run has a worktree of its own.

- The bookmark of a kept answer stays in the margin; before that it shows only under the pointer.

- Settings, "Small jobs on a local model": a switch, then the models of this Mac. The person picks; none is taken by itself.

- Knowledge: one sentence with the weight, a strip of 4 pt in four greys from bright to quiet, each at least 3:1 on the page (yours, plugins, Usta, Claude Code and tools), then rows of 40 in up to four sections. A row names its owner; only what did not load says why. Folds open in place. One Tab stop with arrows inside, Enter opens, Backspace asks before it deletes. The ring and the hover of a row go 12 pt past its text and are rounded, as in the table of a board; the line between rows belongs to the entry around the row, so it never cuts the ring. An unfolded decision is one entry: its words without lines, then what can be done with it in one row (← → or ↑ ↓).

- Window 560 wide, the list in it up to 360 high, six files of a group and "N more". The words of the design, and these of my own: "Files that did not come back: 2" and "The files could not be compared".
- The sign changes places with the hour at once, not within 120 ms.

- The number of a task stands in the margin, its reason in a column of 260, its project on the right. Under 760 the reason and the project go below the name.
- The line under Queue is bright only when a person can do something about it.
- 2026-12-25. **The morning** (`queue/morning.rs`, `home/queue/over.rs`). A task that is over and not yet seen is a row under "While you were away", or under Ready when nobody was away: failed first, then not checked, checked, stopped, skipped. It says how it ended, the one thing worth knowing (a private file in a commit is bold), the time and the price. Its button marks it as seen. The host tells the mornings it keeps to every window that comes; before it told them only at the moment they were made.
- The sentence of Home counts the night: "Overnight 3 of 8 are done, 2 of them checked. One failed, …". "Overnight" is an absence of four hours that covers 03:00.

- The hour of a message holds two signs, the pencil and the way back; Tab goes through them in this order.
- Scenes `queue` and `morning` show both screens without a host.
- The morning stands in columns: time and price, lines, a button of 76. Who did not work has no time. The sentence over it says three numbers at most.
- A dialog with a long list keeps its answers in the footer of the kit; only the list scrolls and fades.
- **A film of What is new** is the real scene in small: 208 × 132, bars for words, no letters. Turquoise is the agent and the one main button, amber the one who waits. All films of a release are equally long, rest on their last picture for at least 0.6 s, and with Reduce motion that picture stands at once.

## Since 0.8.0

- One cell of the bar about checks. The limit has a short form, "Limit 41%", the fuller of the two.
- Home below 720 pt: the night folds what brings no news, never what failed, was not checked or holds a private file.
- The place of a button in a row of Home is its right edge, 76 pt wide where a section has ended work.
- A list that may cost the person something stands above a list that may not. The safe one shows three rows and `N more`.
- In a window lower than 700 points a list under a picture gives its height to the picture.
- What has not been checked yet says nothing in its row: the heading above has said it. The screen reader still hears it.
- The heading of the sheet is the news of the PR (`sheet/news.rs`) for a failure, asked changes, a conflict, running checks and passed ones; its number goes into the line of facts. For every other state the heading names the PR and the foot keeps its line.
- Turquoise in the sheet is the step that asks Claude to fix, as it is the one main thing to do there.
- A window lower than 720 (`road::LOW_WINDOW`) lists the first four files and "4 more".
- The order of victories in one turn: the merged PR, the goal, the checks that pass again.
- Russian: a PR is «влит», not «слит».
- The line at the foot of the tree also says where a carried file is now: «README.md is in lib now · Take back».
- ⌘⌫ clears the filter while there is one.
- A dispute has an amber dot, on the tab and in the line, and no button in turquoise: Usta does not know who is right. The block: `card`, the bar of the agent in turquoise, that of a lost save quiet, a caption, the lines, «Mine · From Claude · Both». After the first letter in the place «Mine» reads «Keep this». More than 24 lines are folded to 12.
- F8 and ⇧F8 walk the places, ⌥1 ⌥2 ⌥3 answer where the cursor stands; elsewhere these keys type what they always did.
- A file opened for a look stands in one place, and the next look takes it; an edit or a second click keeps it. A new tab stands behind the one in front. After a close the right neighbour is in front, or the left one when there is none. Files of one name are told apart by the nearest folder that differs.
- One reason is told at a time, the eldest, and how many more there are. A file that is gone comes before one that was not saved, that before unsaved text of an earlier day, that before what can only be read. No button is turquoise there.
- Nothing typed: the sessions that wait, recent files, sessions, commands, projects, and a quiet line of signs: `>` commands, `%` text, `:` line. The sign stays in the field as a letter, there is no plate.
- A row of a file: the name with the letters that were met in bold, its folder quiet, at the end who edits it and the letter of git. No icons.
- Nothing found: «Not found», then «Search the text of the project» and «New file … in …».
- The list has rows of one height (24), the replacement stands under its line: struck out on red, put in on green. The button names what it will do, «Replace 18 in 3 files», and is there only while the replacement is shown.
- Marks of git stand between the number and the text: new a solid bar, changed a dashed grey one, removed a red tooth between two lines. The form differs, the colour only helps.
- ⌘F opens a line of 32 above the text: the words, «2 of 9», `Aa`, `ab`, `.*`, before and after. Found places are grey, the current one brighter: the accent stays with the cursor. Escape closes it and leaves the place chosen.
- An edit that came into a text without unsaved changes glows: 10 % of the accent, gone after 1.2 s; with Reduce motion it stands for that time and goes. An edit beside unsaved lines says so for 10 s: «Claude changed 2 other places here. Your edits are intact. · Show · Undo».
- Three parts need 640 points of width. In less the other side stands under my lines, as in a dispute with the agent.
- One bright deed: "Finish the merge", and only when nothing is left.
- The words of the editor are said in Kazakh too (`words/kk/code.toml` and the commands). They were written with the dictionary of `kazakh-words` and nobody has proofread them yet.
- `editor/`: `page.rs` the open files and the keyboard, `tabs.rs` the head, `path.rs` the line under it, `reason.rs` the one line that says why something is not as usual, `nothing.rs` the page without a file.
- A tab has no frame and no cross at rest: the one in front is bright with a hairline under it, an unsaved one has a white dot, and the pointer turns the dot into a cross. A look is in italics. What does not fit stands in a list with a number.
- There is no turquoise button on the page of code.
- Code in the editor has the colours of the chat: `look/code.rs` gives every name a grammar can say one of the roles of `[code]`, so a look needs nothing new. The number of a line is `ink.off`, the line of the cursor `ground.inset`, a warning is quiet and only an error is red.
- The caption of the floor is a choice of two words, «Files · Commits»; the chosen one is bright. A row is 24, a step 12, no guide lines. A changed file has the letter of git at its end, a folder the number of changed files in it, an ignored one stands at half ink. An agent at a file shows the sign of what he does, reads or edits, while he does it and 3 s after.
- In the tree one types to filter, there is no field to click. Escape brings the tree back as it was, a second one gives the keyboard back.
- At the right end of the path: «Reading the project…» or «2 errors», nothing else.
- Lines above the text: «Hints run the code of this project: gopls. Start · Not here», «gopls stopped 3 times. Start again · Copy its journal», «No gopls on this Mac: no hints, no errors. Copy the command · Don't show». Usta installs nothing.
- The line stands between the questions and the first section of Home, `ROW_LG`, all of it in `ink.quiet`, with a sign in the lane and a chevron after the words. It opens in place: files with their places, then Warn both, Open both, Hide. At most two lines, the rest under "3 more". No amber: nobody waits for an answer.
- The same file in other places is never on Home, only the sign `UsersRound` in the head of a file, with its words in the tooltip.
- The menu of a message has "Continue separately" and, in a repository, "Separately, in a worktree of its own". Neither is a sign in the margin: two signs there are enough.
- The goal card has the sign of going back (`Undo2`) before Status, only while there is a point to go to.
- **A question about safety** (`dialogs::weigh`): title, one sentence, the exact commands on the inset ground (whole, an empty line between two, scrolled from 320 on), one quiet line with what follows. The keyboard stands on the safe answer, so Enter never says yes. "Trust the folder" is the one turquoise action, "Open without git" a word, Cancel at the end.
- Signs nobody can see and long gaps in such a command are shown: `⟨U+202E⟩`, `⟨␣×500⟩`.
- Changes of a folder whose git is closed hold the notice alone, at the top: no "No changes yet", which would not be true.
- The question is the usual dialog and not the card inside the panel that Polina drew.
- The three facts stand in the box of the comment, above its field, one line each, with the sign in front. Nothing jumps: their room is kept while they are read.
- The switch Files / Messages is there from the second message on.

## Since 0.9.0

- **The strip of a pass** stands under the head of the chat: `ROW_LG`, "3 of 7" in `type_meta`, segments of `home::SEGMENT` up to ten matters (behind in `fill::idle`, here in `foreground`, to come in the hairline's colour), "Later" with its key and a cross. No colour: amber stays with the card, turquoise with its button.
- The end is one toast: "5 decided. 2 put off."
- The keyboard always lands on what is read first (the request, the diff, the sheet of the PR), never on a button that sends something; only the one button of a notice takes it, because it repairs.
| Need | Use |
| - | - |
| Two looks of one screen | `glass::Curtain`: the pair in the flat body of its device, the earlier look left of a 2 px white hem, the later one right of it, a round grip of popover ground on the hem, "Before" and "After" as chips at the lower corners while there is room. The places are framed in the agent's turquoise, because it changed them. The curtain sweeps once from the right to the largest change on the one curve; ← → move it, Space turns the whole picture over, ↑ ↓ go to the next screen, Enter accepts |
| The looks of a turn | one line under the proof, "3 screens look different", with a chevron; it unfolds to the picture and the words beside it (under it for a page), with the platforms as a segmented choice. While it is open it has the one filled button, unless something is written in the message box |
| Need | Use |
| - | - |
| Point at an element | `glass::Pointing`, an overlay entity above the cursors, asleep until Point or ⌘⇧S. The element under the pointer keeps its light and everything around it is dimmed (`pointing::AROUND` of the scrim); the frame is the white of the person's finger, 2 px, 3 px outside, and glides to the next element on the one curve. A chip of popover ground says the name bright and the kind quiet, below the element, else above it. A button is meant as a whole, not the icon inside it; ↑ goes out, ↓ in, ← → along, Enter gives, Esc leaves. The line under the screen says "Click what you mean, Esc leaves" and Cancel, its height does not change. The wheel still scrolls the device, touches and keys do not reach it. When the picture changes the frame goes and the screen is read again |
| A pointed element in the message | the tile of the shelf: the cut picture, the name, "Button · Harbor phone". In the feed the same as a small tile |
- The search stands under the proof of the turn, above the message box: an offer in one line, then the sentence with the run and its time, the track, then the finding.
- The track has a place for every state of the files. Passed is a green dot, failed a red upright stroke, not checked an empty ring, still to try a small dot; what is ruled out is dimmer. The turquoise ring goes to the place that is being checked along the one motion.
- The card of a rule is no box: a sign in the lane, one quiet title, the rule in `type_body`, its files in quiet ink, then the answers in one row with a neutral first one. It never takes the turquoise and never the amber: nobody waits for it.
- Its own sign (`Scale`) hangs at the right of a message, under the pointer or while the keyboard is on it.
- A saved rule folds into one line with Open and Delete, and a quiet line under it says who reads it.
- What is wrong with the words in the form stands in the form and goes with the next letter.
- **The sheet of a question on the side**: popover ground, hairline, `LG`, `width::SIDE_TALK` 380, at the right end of the text above the message box; it moves nothing. Questions in `type_meta` quiet, answers in `type_body`, then the field, copy and a cross. It is summoned by the person and closes with Escape or the same key.
- A row speaks of checks in the words of the proof: "Ready, tests passed", "Tests failed", "Finished, not checked". It never shows a typed command: two checks or an unknown command are "checks".
- The answers of a request stand in one order: Allow, Deny, Reply, then what changes the mode, and what is remembered ("Allow always") last with its sentence under it. Where Claude Code offers nothing to remember, the button and its sentence are not there.
- A form that adds closes when it is done, and what was added is seen: on Home the queue is unfolded, elsewhere a toast names it and leads there. The list "In the queue now" and its Undo inside the form are gone, a task is taken back in its row.
- A grey example in a field is never something that could be taken for a choice: an hour is a value.
- A strip over a file is never cut: what is asked goes on in the next line.
- What a project can run is offered in the preview with the whole command beside one button (`about_an_app_that_never_ran`), for a site, a server and a phone alike. A command that comes with the project still waits for its approval on the page of the project.
- A folded line with sessions keeps its arrow and a number; an unfolded one shows its arrow under the pointer, as before.
- Escape on Settings: in a field it leaves the field, then it leaves the page.
- The message of a commit is a field that grows from one line to twelve. Enter commits, Shift+Enter begins a new line, Down goes to the files from the end of the text.
- "Add the request" is a quiet word under the field, there only while the message has one line.
- The chip of a pointed element begins where the element begins. It stays inside the picture when it fits there and goes past the edge of a small phone when it does not; it never leaves the panel, and the kind is cut before the name.
- A hole in a dimmed picture is four masked fills of the whole picture (`pointing/face.rs`), never one quad with uneven borders: the shader picks the border by the quarter of the quad.
- `folio::lines` keeps the air of a field outside of its text, so a text that scrolls shows whole lines only. The form of a rule comes to rest on a whole line after the wheel.
- The form of a rule is brought into sight when it opens, while it is written and when something is wrong with it (`session/rule/sight.rs`): whole when it fits, else its beginning.
- `field::beside_nothing` ends `sheet::GAP` before the text; less than `field::LEAST` is no zone at all.
- A version that is ready says two things in its cell: "Usta 0.9 is ready" in the quiet ink, "Restart" in the bright one, one press for both. In a narrow bar the verb stays alone beside the feather.
- What Usta does by itself is not shown while it goes on. Who asks for it ("Look for a New Version") sees the download in the cell.
- What leaves the Mac is said under its switch in Settings as a visible line, not as a tooltip.

| Need | Use |
| - | - |
| A part of the queue | `Item::Routines`, the heading of a section (36 above it), only when there are schedules |
| What to press beside a sentence that has a line of its own | under the sentence, at its left edge, 8 below it. Beside a bar it stays at the right of the bar |
| A picture that flies into the message | `motion::down_and_across`: one spring, down first and then across, so it is under the line of the state before it reaches the text. Its words come over 170 ms, 90 ms before the spring rests |
| The cross of a piece | beside the words in `fill::idle`, bright under the pointer; over the picture only when a piece has no words |
| The line under a live screen | never two lines: when the words and the buttons of the device do not fit, the buttons fold into "…" (`glass/room.rs`) |
- The order of a comparison is one at every width: head, checks, change, what the agent says, picture, time, cost, questions. In a narrow window a row that says itself has no name above it. "Touched checks" is no row, it is a second line under the checks.
- `Take this` is `offered` unless a check fell, then it is a `word`.
- Under the track of a finding stand two words in `type_note`: the first ends at the last green place, the second begins at the first red one. How many runs agree is in the tooltip of the headline.
- The rule beside a message is `state.failed` while the finding that names this message, and no other, is in sight.
- An offered rule is `type_living`, under it one line of `type_meta`; the words of the person are in its tooltip. Its button says Save the rule, because no title does.
- The signs of a message stand in one place, left of it: change, go back, make a rule. Where they do not fit beside the hour they take its place. In a narrow lane there is room for two, then the rule is in the menu of the message.
- Under the title of a chat another agent stands before the worktree, because a narrow head cuts the end.
- A command that ran without asking stands in the notice with a copy sign in its block; there are no details to hide.

## Since 0.10.0

- The sign of the phone stands before Pin. Quiet and without a word while there is no link; with a link the word "On the phone" in the ink of the text. Never turquoise (it is no agent) and never amber (nothing waits). In a tight head the quiet sign goes into the session's menu.
- The word opens in `motion::BASE` when the link comes, and is simply there with Reduce motion. Its card is a popover of `width::PHONE` 296: the state, one quiet line, one neutral action. The code is black on a white plate in every theme, 3 px a module, four modules of quiet around it.
- A request that is answered elsewhere keeps its card, whole, with "Answer on the phone or in the terminal" and one button; its options stand without digits and without a hover. The sidebar and Home say what it asks, as for any other question, and the button of Home leads to the terminal of the agent.
- "You denied it, but it ran" is bold, stays, and goes to a line of its own when the chat is narrow; the command is always seen.
- **Several ways** (`new_session/several*.rs`): the list takes the place of Runs in and Agent; one left folds back into the usual form with its hint in the task.
- **The comparison** (`variants/`): a grid of `variants::Grid`, names of `variants::NAMES` beside the columns while a column has `variants::LEAST` 220, else above them. The row of the answers stands at the bottom and does not scroll. The picture has its room from the first frame. ← → and 1 to 4 choose a column, Enter opens its chat; nothing is taken by a key alone.
- A schedule is a line of the queue with a small grey switch in the margin instead of a number. The next run stands in the column of the reason, how often it comes behind it. Off, the name is quiet and the line says what it was.
- Four schedules at once, the rest folds.
- In the form "On a schedule" puts the days and the hour in the same row and takes the row Where away: every run has a worktree of its own.
- A section Database under the worktrees of a project: one switch, then a row for every base (the name in mono, what it is in quiet ink), then a quiet sentence for what is not known. A project without any of this has no section.
- **The foot of Changes, when something is missing**: one quiet line says what for, a command stands under it in mono only where Usta can run it, the block is the one way in. Never two ways side by side.
- **Home**: under the collisions a quiet line with `CloudUpload` for each project with commits that are only on this Mac. It is hidden while an agent works in the project folder.
- **The question before a merge**: what is left open stands between the figures and the way of merging, in the ink of text, without a sign.
- **New session**: the hint of the branch follows the words of the task. "From issue…" keeps its place while the task is written.
- One dot, in the ink of the text, marks a file with unsaved text: in the tab, in Files, and on a closed folder that holds it.
- Home has one quiet line for unsaved text, above the collisions. It is not amber: nothing waits for an answer.

## Since 0.11.0

- **The line of work** (`workline/`, `tokens/workline.rs`): on the hairline under the head, from the left edge of the text, axis 51.5, 8 of page below it, the name of the chat 3 higher than without a line. Steps of 28, closer when there are many, never under 9; then the oldest fold into three dots, and a click on them turns the page. It is as long as the work.
- Signs: a dot 4 `ink.quiet` answered; a ring 6 edited, not checked; a disc 6 `state.passed`; a cut 2 × 12 `state.failed`; a dot 4 `ink.text` with a line of 2 `accent.mark` in 40 at work; a disc 8 `state.waits` at its end; a notch 2 × 4 under its sign a commit. What was undone is a dot 4 `ink.off` on a dashed thread. They differ by shape, not by colour alone.
- Up to eight steps of the plan are parts of the turn, more are one share. Without a plan it grows with every step that is done and never comes to its end by itself.
- Amber once: while the card is in sight the disc is `ink.text`, when the card has left the view it is amber.
- The thread between two requests is brighter where the chat is being read.
- A new request comes over 170 ms while the others glide; a turn that ends folds into its sign over 360. Nothing on the line moves without end. Reduce motion: everything is at its place at once.
- The hint is 320 wide on the popover ground, 200 ms after the pointer came, and follows it at once from then on. It is not there for the request the chat was just led to: the chat tells it, and the hint would lie on it.
- Not there: an empty chat, a shell, two chats side by side, the chat beside Code. There the row of the steps stays.
- A bar whose buttons do not fit breaks into a second line. It never squeezes its words.
- The price of a choice stands beside the choice, in one quiet line, and names the button it belongs to: "“On GitHub” drops 2 lines" and the lines themselves. No colour, no question afterwards.
- The name of a button says all that it does: "Save and commit". The file that is not saved is named in its tooltip, and in one quiet line with Save before a push or a merge.
- On Home a row of checked, unsent work has `Push` in place of `Review`; the sentence of Home says it instead of "Nothing needs you". No amber.
- An arrow to the right opens something here; what opens in the browser has the external sign.
- One hint on hover or one quiet line, never a screen of explanation: a request to install, the cells of the bar, the model line, the sign-in step, the night in the form of a task.

## Since 0.12.0

The glass and its tokens are under Glass, the rules of motion under Motion. What else changed:

- **The sign of a session** (`session_sign`, `tokens::sign`): nine dots, a dot is 3, the gap 2, the sign 13; an unlit dot is 22 % of its ink; a running dot dips to 25 % once in 1.6 s, and the dots run only in the head of the open session, the view that a working agent wakes anyway. A view asks `session_sign::dots_of(id, cx)`, `ink_of`, `word_of` and `signal::own`. The sign is given by `ade_core::Worn::handed_out`, the colour and the dots that were taken longest ago among the living sessions, free ones first, and is kept with the session; an old session wears what its id gives. The colour of a sign is the colour as written, in every look and on every desk; the word of a pill has an ink of its own (`Look::session_words`), moved along the hue until it reads on its fill.
- **A state in a word is a pill**, `pill::pill(id, word, Says)`: one pale fill of its ink at `pills.share`, no edge, 20 high with 8 at its sides. `Waits 3m` on Home; `Working` in the colour of the session, `Needs you`, `Ready`, `Failed` in the head of a session, only when neither the list nor the bar says it. Pills on the rows of Home under `Working` and `Ready` come with the cards of the next step.
- **What waits lies on the warm sheet**: on Home the open question and every other session that waits, in a session the card that waits, in a team the card of a helper. Rows on it lie on `glass.plate` (`surface::insets_of_what_waits`); what must hide text on it takes `surface::ground_of_what_waits`. Without glass only the open question on Home, and in a session the card, has the amber line.
- **The line of work** draws its step under way in the colour of its session (`session_sign::ink_of`); green and red stay what they are.
- **A question of several answers** is answered in its card: every option is turned on and off by a click, its digit, Enter or Space, a tick shows what is chosen, and `Reply` sends the set. Home does not offer such a question: one click there would send one answer.
- **A failed agent of the team**: its page draws why it fell (`TEAM_WHY`, body) and what comes next (`TEAM_NEXT`, meta, quiet) under its head, and `Ask to start again` (`TEAM_AGAIN`, `.offered`) first among the ways when nobody leads it any more. The button puts a draft into the message box and sends nothing.
- **Stopping git by hand**: after `waits::GIT_RUNS_LONG` 3 s of a commit or a push a row stands over the buttons of the foot of Changes (`CHANGES_STOPPING`, `CHANGES_STOP`), in the shape of "Bring into the project": a quiet sentence and a word button at the right.
- **A reason and the act that answers it never part**: the line about what was merged carries its button (`Take` or `Merge`) with its reason, and it stands once, at the foot of Changes when that is in sight, else in the chat.
- **A refusal that names who is in the way offers the way out beside it**: `Free` beside `Open the project` when sessions that only answered hold the worktrees.
- **The card on Home of a session that asks** says the last line of the answer as it was written: marks of a heading, paired `**` and backticks are taken off, hidden signs are spelled out. A line that cannot be told whole (an item of a list, more than 240 letters) leaves the card with `Asks you`.
- **The tooltip of a session row** says what the row says, each time it is drawn (`ids::SESSION_TOLD`).
- **A question that has more to say than the decision needs** says the decision in two sentences and puts the rest below an empty line, one line for each kind of thing, only the kinds that occur. The note of every question is one element, `ids::QUESTION_NOTE`.
- **A place that was shown stays in sight** in the editor: a room of another height shows the place again, until a hand ends it: a wheel or a press in the text, a cursor that moved, a text that changed.
- **A folder that is not watched** says so in one quiet line of Changes with `Refresh` beside it; a file whose content is not on this Mac says so in the place of its diff, like a binary one.

## Since 0.13.0

The strip, the list of projects and the heads are under Spacing and size, Column heads and Adapting to the window, what moves is under Motion. What else changed:

- **Home is islands in lanes.** `Needs you`, `Working`, `Ready` side by side under flat capsules with a name and a count; the amber dot of `Needs you` only with a number. An island says its sign and project, the mark and the pill of its state, its name, what it does now, its steps or its line of work, the lines it changed, how long, and one next act as a button. What waits lies on the warm sheet without a hairline; without glass it has that of a card, and the open question the amber one. Four islands of a section, then `N more`. What would not fit is told whole under the pointer. An empty lane keeps its room, so an island that comes moves no other lane.
- **A lane is no parent of its islands:** it has no element id, its bounds are told by an empty child. An id there would change the path of every island with its lane and begin its hover, its sign and its words anew.
- **The overview** says how things stand and is no list of sessions: the sentence, the branches with their lines in the colour of their session (dashes while it works), one bar for the last check of each, the limits under `Limits`, a cost under `Spend` only when there is one, the queue. It is `surface::island`, and called over the lanes `Material::Overlay`.
- **The command island** holds no text of its own: the first letter opens the palette with it. While the palette is open the island is not drawn, it is the palette. Plain words get a door at the foot of the palette, `New session with these words` (⌘Enter); nothing goes to an agent before `Start` there.
- **The message box is an island**, and a question of the agent stands on it: the last thing that waits, and only a question that is answered here. A permission, a plan, a question beside another chat or beside the code keep their card in the chat. The keyboard is not given to the question by itself; from an empty box ↑ goes to the last answer and ↓ to the first, choosing nothing, and the box says `↑↓ · Enter` exactly while that holds. A key that scrolls does not make the card rest again, the wheel does.
- **Two ways out of the message box while the agent works:** the word `Send` puts the message into the queue, the flash beside it sends it into the turn. The flash is quiet, has no word and says in its tooltip what happens to the work. Over the queue the same act is the word `Send now`: muted while the turn goes on, bright when the queue is held.
- **Find in a chat** is one quiet line over the conversation, like that of a file: the field, the count, up, down, close. Found places have the same two grounds as in the code.
- **Saved requests** take the place of the three examples in an empty chat, at most five rows with a bookmark; the rest are in the search. With nothing saved nothing changes.
- **The block of an issue** under a field is one component for both forms, `new_session::Shown`; in the form of a task it has one more line, the branch. The rows of a list are a small tick, the words in at most two lines and, under them, one quiet line about the issue and a second one where there is something to beware of. They take the place of the field.
- **The forecast of the queue** is one quiet line in the muted ink under the line of the head, two in a narrow window. No second bar, no colour, no warning sign: the names say enough.
- **A call of an MCP server** wears the plug, the sign of Connections. Its state is one quiet word with the time beside the name; only an error is red and only a wait for the person is bright.
- **Settings lie on the glass of the window like Home:** the list of chapters is a card of 216 that is as high as its rows, the chapters are cards of at most 720, the gap of the window between them. The chosen row has the plate and the bright ink. A chapter names itself in quiet ink at its top, without a rule. There is no running head: the list says where the page stands.
- **Voice:** a field at rest shows nothing new; only long texts have the quiet microphone at their lower right. While it listens the microphone wears the accent, and one quiet line under the field says what goes on; in a search bar of one line it stands at its right end, in the palette in its foot. A form asks `folio::blank` or `folio::lines` and hears by itself; a masked field (`Blank::secret`) and a field of code (`Blank::code`) never do.
- **By cable.** A phone is a row: name, how it is connected, and either `Choose` or one line with what to do. No warning colour for a phone that only waits for a hand. `Hot reload` and `Hot restart` stand in a row of their own under the strip of Preview, only while `flutter run` goes. The log of a phone is folded to one line under the screen; its lines are those of the log of the services.
- **The card of a deed on a phone** says the deed in words of a person, `remove this app from your phone`; under it stand the phone, the app and the file or the line, no JSON. `Allow always` is not there.
- **A setting is heard whole:** `page::setting` gives the hint under its name to assistive technology as its description, and so does the heading of a section on Home with its tooltip. The switch for the closed lid is such a row and nothing new to look at.
- **Ids for tests and the driver:** `home-command`, `home-command-send`, `palette-scrim`, `palette-tell`, `island-chat`, `island-composer`, `island-field`, `island-asked`, `composer-answer-keys`; `waiting-card` is the sheet of the island while a question stands on it.
- **Gone:** `SIDEBAR_WIDTH` and its range, `TRAFFIC_LIGHTS_ON_A_PAGE`, the tokens of the floor of commits (`commits::LEAST`, `BESIDE`, `GRIP` and the like), `home::WHY`, `home::OF_A_PROJECT`, `home::SPENT`, `home::LINES`.

## Since 0.13.1

- **Voice:** the microphone is a switch. At rest quiet, "Dictate" with its key; while it is on it wears the accent and says "Finish dictation". The line under the field says what goes on: turning the microphone on, listening and in which language, a download with its percent and a way out, finishing, or the reason.
- `Spot` names a place and a `Page`: how the text there is read, where the cursor stands, how a range is changed. `Page::unless` sends the words into the kept draft while the field shows something else.
- Keys: ⌘D, Dictate, everywhere outside the text of the code editor; F4 the same.

## Since 0.14.0

- A screen that is only looked at has no buttons of the device, no `Take over`, no cursor and no tip about touches. Its one act, the picture, is an icon in the strip of Preview, between `Point` and the board.
- **A new version proves itself in three steps**: it begins beside the old one, it begins in its place, it stays with its history open. Each failure brings the old one back, and only a program that holds the pulse may be ended for it.
- **A question about a thing Usta cannot know** leaves it alone by its first answer and offers the other as a second button, instead of guessing.
- The sheets of the islands fill their room at every moment of a motion; what is written on them is laid out once and slides.
- A row of tabs that has no room gives up, in this order: its air, its numbers, its long words, the button beside it.
