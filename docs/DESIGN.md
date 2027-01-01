# Usta design system

The look is called «Лист», the sheet: a black page, a column of text, and a margin beside it where everything that is not text hangs. Since 0.12.0 the sheets lie on glass, the look «Острова»: the window shows the desktop through a wash, and what is read or pressed lies on flat islands on it. Since 0.13.0 there is no sidebar: a strip of capsules stands on top, and under it the middle and the side panel, on Home an island for every session. This file turns it, and the rules in `docs/VISION.md` → Visual design, into code you can call. Start a new screen here: pick a role, then a component, then a token. A view never invents a colour, a size, a gap or a curve.

See every token and component in one window:

```
cargo run -p ade-ui -- --gallery
```

The gallery opens without a store, a bridge or settings, so it is safe to run next to a real Usta. It starts with a table of contents; each section has an id (`ids::gallery_section`), and a click on its name scrolls to it.

## Where the rest is

This file holds what is true of every screen, and stays under 500 lines (`ade-core` `short_reading::`). The rules of one component or of one surface lie beside it in `docs/design/` and are read when that surface is touched: `git grep -n -i '<its name>' -- docs/design` finds them.

| What | File |
| - | - |
| Components, the table Need → Use; the first run; the living code | `docs/design/components.md` |
| 0.6.0 to 0.6.2: Home as a sheet, a request, the update and its feather, search, the proof of a turn, two chats, the foot of Changes | `docs/design/since-0.6.md` |
| 0.7.0: a pull request, the guard, hints, Settings → Shortcuts, the demo, services and logs, the status bar, the road of Changes, the first message, the night, the queue and its morning | `docs/design/since-0.7.md` |
| 0.8.0 to 0.11.0: the sheet of a pull request, the editor with its tree and its search, a dispute, the phone, several ways, schedules, the line of work | `docs/design/since-0.8-0.11.md` |
| 0.12.0 to 0.14.0: the sign of a session, a pill, the warm sheet, several answers; Home as islands, the command island, the message box as an island, the voice, a phone by cable; a screen that is only looked at | `docs/design/since-0.12-0.14.md` |
| 0.15.0: the request and the card of an MCP server, the sign of the servers in the head of a session, the bar of the calls; the line under the name of a chat, the comment for an issue, the card of the night; a mark in the code editor; a fact on the page of a project, a theme of the gallery; the chapter `Only on this Mac` and the card of the week; the sign in the menu bar | `docs/design/since-0.15.md` |

A later file overrules an earlier one, and this file overrules them all. At a release a rule of every screen comes here; a rule of one surface goes into a new `docs/design/since-<version>.md` or into its row of `components.md`.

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

The key is the name of the role in a look file (`crates/ade-ui/src/look/ready/*.toml`); its value stands there, or is mixed from others in `look/mod.rs` when the file writes none, and the gallery shows every one (`--gallery`, Colour). A look is one TOML file, read once into `Look` and worn through one door, `look::wear`, which dresses GPUI Kit from the same roles (`look/kit.rs`).

**A view asks for a colour** from `cx.look()`, `fill::*` or `cx.theme()`; a size and a length of motion are a token. The fills, `code::source_text`, `code::text_color` and `Sign::ink` take `cx` for that. The tests `roles::no_view_names_a_colour`, `no_view_names_a_size` and `no_view_names_a_curve` read the sources and name the line that breaks it: they refuse any number inside `px(…)`, a share inside `opacity`, `alpha` and `mix`, a hex colour anywhere in a string, and the colours the kit thinks up by itself (`theme.blue`, `chart_1`). A length of time may stand only as a named constant of the files listed in `roles::CLOCKS`.


| Role | Key | Call | Use |
| - | - | - | - |
| Ground | `ground.page` | `theme.background`, `theme.sidebar`, `theme.title_bar` | the paper of what is read and every knock-out; under it lies the glass, see Glass |
| Inset | `ground.inset` | `fill::inset(cx)` | a code block, the terminal, key caps |
| Waits | `ground.card` | `fill::card(cx)` | the card of an agent that waits, nothing else in the chat |
| Popover | `ground.popover` | `theme.popover` | menus, the palette, dialogs, toasts, cursor labels |
| Hover | `ground.hover` | `fill::hover(cx)` | a row or a word under the pointer, on a pane; on `glass.chrome` a plate of glass |
| Selected | `ground.selected` | `fill::selected(cx)` | the current row or option, its text in `foreground` |
| Menu row | `ground.menu` | `fill::menu_row(cx)` | the lit row of a menu; on a popover the hover fill would not be seen |
| Pressed | `ground.pressed` | `fill::pressed(cx)` | a word or a row held down |
| Hairline | `line.hair` | `theme.border` | every 1 px line, written `border_1()`, `border_t_1()` … or `h(layout::HAIRLINE)`, never `border(layout::HAIRLINE)` |
| Field line | `line.field` | `theme.input` | the line under a field, the edge of a toast |
| Switch, off | `line.switch` | `theme.switch` | |
| Scrim | `ground.scrim` | `theme.overlay` | under every dialog, over the whole window |
| Text | `ink.text` | `theme.foreground` | |
| Quiet text | `ink.quiet` | `theme.muted_foreground` | meta, hints, signs in the margin |
| Control | `ink.control` | `fill::control(cx)` | a live control: Auto, Opus, High, Show all |
| Readout | `ink.idle` | `fill::idle(cx)` | a figure, a chevron, a hint, a task that is still to come. Too dim for a lit row: there it turns into `fill::idle_lit` |
| At rest | `ink.at_rest` | `fill::at_rest(cx)` | a tool of a row that nobody points at |
| Off | `ink.off` | `fill::off(cx)` | what cannot be used now, without a plate |
| Agent, a word | `accent.agent` | `theme.primary` | words of the agent and the one primary action |
| Agent, a sign | `accent.mark` | `theme.ring` | a ring, a dot, a tick, a rule, progress, the eagle, the line of a field that has the keyboard. A light look needs a deeper turquoise for words than for signs, so never take one for the other |
| Waiting | `state.waits` | `fill::waiting(cx)` | what waits for the person: a dot, the tint of the warm sheet under it (`glass.card_lit`), and without glass a hairline around it. Never a button or a counter; the one amber word is that of a state pill (`pills.waits`) |
| Passed, failed | `state.passed`, `state.failed` | `theme.success`, `theme.danger` | short words, dots, figures of a diff |
| Added, removed | `diff.added`, `diff.removed` | `fill::added(cx)`, `fill::removed(cx)` | the ground of a diff line. Both have one weight: the red used to shout |
| Drawn outline | `drawn.edge` | `cx.look().drawn.edge` | the outline of a node, a lifeline, the base of a chart |
| Series | `drawn.series` | `cx.look().drawn.series` | the series of a chart, in this order, never by rank. The order passes the colour blindness checks on the page's black; from the fifth series on everything is the one grey. The accent is only for what the drawing calls the one thing that matters |

Turquoise has two roles: `accent.agent` for words and the one solid button, `accent.mark` for signs, rings, lines and progress. They are one colour in a dark look and two in a light one, where a word needs 4.5:1 and a sign 3:1, so a tick, a dot, a rule or an icon takes `theme.ring`.

An agent that shares its role with another working one, or shares a device with it, also gets its own sign: a shape and a colour from its id (`agent_look::sign_of`), one of six shapes in one of four colours. The session's own agent is the turquoise hexagon. Alone, a subagent needs only the icon of its role.

`cargo test -p ade-ui --lib contrast` checks the pairs on every surface they meet: 4.5:1 for text, 3:1 for controls and rings.

Status is never colour alone: a dot comes with a word, or with a tooltip that says it. Selected is always stronger than hovered, by its fill and its brighter text, never by a bar.

## Glass

The window is glass, the islands are sheets of denser glass on it. The key is the name in the table `[glass]` of a look file; `black.toml` and `light.toml` write theirs, and a theme of one's own may write any of them. The values stand in those files; the gallery shows the sheets (`--gallery`, Islands).

| Token | Use |
| - | - |
| `glass.window` | the wash over the desktop, painted once under everything; the field between islands |
| `glass.clear` | the wash of the stop `Clear` |
| `glass.field` | the window without glass |
| `glass.chrome` | the strip, the status bar, the capsules and the command island of Home, the message box of a session |
| `glass.card` | a session on Home |
| `glass.pane` | what is read for long: chat, diff, terminal, a page |
| `glass.overlay` | whatever covers an island; opaque |
| `glass.hair` | the 1 px line around an island |
| `glass.shadow` | under `glass.overlay` only |
| `glass.plate` | under the pointer, on `chrome` |
| `glass.plate_lit` | under what is chosen, on `chrome` |
| `glass.plate_down` | under the press, on `chrome` |
| `glass.card_lit` | an island that waits: the card with 8 % (light: 12 %) of amber, as dense as `glass.card` |
| `sessions.inks` | sign, mark, line of work, fill of the pill of a session; the same in all dark and in all light looks |
| `pills.share` | how much of its ink the fill of a pill takes (Graphite 0.12, High contrast 0.06) |
| `pills.waits / failed / passed` | the word of a state pill |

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

## Looks

- Black is the look of Usta; the five others are drawn on their own, none is Black turned over. All are flat: no shadow, no glow, no gradient. Each has its glass: `black.toml` and `light.toml` write `[glass]`, the other four and a theme of one's own get theirs by one rule from their ground (`look/material.rs`).
- A colour is a role of `look/`, never a value in a view. A new look is one file in `crates/ade-ui/src/look/ready/`, and the tests in `contrast.rs` say whether it can be read: words 4.5:1, signs 3:1, High contrast 7:1.
- Kiiz is felt: warm paper, words of the code in madder, indigo and grass. Dala is the steppe at night: blue ground, warm ink. Neither carries an ornament.
- In a light look amber is a dot and a line, never a word.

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

## Spacing and size

`space::S0_5` … `space::S12` = 2, 4, 8, 12, 16, 20, 24, 32, 40, 48. Parts of one control sit closer than related controls, groups closer than sections. Heights come from `size`, never from `space`: `ROW_SM` 28, `ROW` 32, `ROW_LG` 36, `ROW_XL` 40, `SUBBAR` 44, `ROW_TWO` 48 (an active session in the list of projects), `HEAD` 52 (the strip and every clearance under it: toasts, the list of projects, the foot of the demo), `ISLAND_HEAD` 46 (the head of a session, the tabs of the panel, the head of a page inside an island, a running head, the axis of the line of work), `CAPTION_LINE` 16 (one line of a caption, for a row that must stay one line high). An entry of the feed is `sheet::ENTRY` 26.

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

**A part goes whole or not at all.** A line made of parts, as the place and the count under the name of a chat or the sum in the bar of MCP calls, is a row that wraps and shows one line: a part that has no room leaves whole, the least needed first, and no stump of it stays. The whole sentence stays in the tooltip and for a screen reader.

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

## Speed

- A row that nobody sees is not built: `lazy(height, always, build)` keeps the room of a row and builds it in prepaint only near the view. Its state is read before that, because element ids differ between the phases.
- A menu is built when somebody points at its row, never for every row.
- `Sidebar` and `SessionView` are cached columns: whatever they show, they must observe (`tests/cached_columns.rs`).
- The side panel is kept too, but only on Changes (`kept::side_panel`): an open diff rests while an agent works beside it. Preview and Terminal are drawn with every tick, so a live device, checks and shells never freeze (`tests/cached_panel.rs`).
- The figures are history: the sections named frame times in `docs/history/PROGRESS-phases.md`, and the measurements in the file of each release after it.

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
| A card that asks | ⌘⇧A scrolls to it and puts the keyboard on it, Tab goes to the first answer; "What an agent asks" in `docs/design/components.md` has the rest |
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

- the active goal cannot yet say Achieved or Failed: the transcript's `goal_status` record is not documented (the decision stands in `docs/history/PROGRESS-decisions.md`, grep `goal_status`);
- a typed command that starts a listed name (`/security`) still runs the listed one on Enter, as Claude Code's own completion does;
