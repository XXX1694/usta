# Usta design system

The look and the rules in `docs/VISION.md` → Visual design, turned into code you can call. Start a new screen here: pick a role, then a component, then a token. A view never invents a colour, a size or a gap.

See every token and component in one window:

```
cargo run -p ade-ui -- --gallery
```

The gallery opens without a store, a bridge or settings, so it is safe to run next to a real Usta. It starts with a table of contents; each section has an id (`ids::gallery_section`), and a click on its name scrolls to it.

## Where it lives

| File | What it owns |
| - | - |
| `crates/ade-ui/src/theme.rs` | The palette, written once, and window geometry (`layout`) |
| `crates/ade-ui/src/tokens.rs` | Spacing, sizes, radii, type scale, motion, glow and halo |
| `crates/ade-ui/src/fill.rs` | Colour roles that the kit has no name for: card, inset, hover, selected, focus ring, waiting, idle |
| `crates/ade-ui/src/contrast.rs` | Tests: every text and control colour against every surface it sits on |
| `crates/ade-ui/src/column_head.rs` | The 52 px head of a column: dragging, the traffic lights' room, the sidebar toggle, the "N need you" counter |
| `crates/ade-ui/src/segmented.rs` | The segmented control, at its own width or across a form's lane |
| `crates/ade-ui/src/choice.rs` | The button that opens a list and shows the current choice |
| `crates/ade-ui/src/key_caps.rs` | A shortcut as key caps, one for every held key |
| `crates/ade-ui/src/dialogs.rs` | The frame of a form dialog and of every question (`ask`) |
| `crates/ade-ui/src/focus.rs` | The keyboard's ring and `Walk`: a list that is one Tab stop with arrows inside |
| `crates/ade-ui/src/signal.rs` | What a session's mark says in a list: amber, red or green dot, or the embers |
| `crates/ade-ui/src/toasts.rs` | The toast column: in-app notices, one per card, newest first |
| `crates/ade-ui/src/session/items.rs`, `rows.rs` | The feed: the gaps between its items, the hanging marks, the one-line rows |
| `crates/ade-ui/src/session/prompt.rs` | What the person said: the bubble, how a long one folds and a huge one gets a page |
| `crates/ade-ui/src/session/walk.rs` | The feed from the keyboard |
| `crates/ade-ui/src/session/subagent/` | The block of a subagent: its row, the stack, its steps and report |
| `crates/ade-ui/src/session/reader.rs` | A long text that scrolls inside its own frame: a request, a plan, a report |
| `crates/ade-ui/src/page.rs` | The page column, the page title, the section title, the section card (`block`, `noted_block`) and the setting row (`setting`) |
| `crates/ade-ui/src/surface.rs` | The card (`Card::card`, `Card::waiting_card`), the card of rows (`grouped`) and the list row (`list_row`, `row_frame`) |
| `crates/ade-ui/src/widgets.rs` | Small shared pieces: icons, dots, status chips, diff stats, section labels, mono text |
| `crates/ade-ui/src/embers.rs` | The agent mark, breathing or at rest |
| `crates/ade-ui/src/marks.rs` | Which glyph a stack, an agent and a kind of action gets |
| `crates/ade-ui/src/brands.rs`, `crates/ade-ui/assets/brands/` | Stack logos: which logo a stack shows, the mark and the tile |
| `crates/ade-ui/src/code.rs`, `code/` | Code blocks and diff lines: colours and cache, `rows` (one line of a diff, the quiet hunk line), `text` and `wrap` (lines that wrap between words and hang) |
| `crates/ade-ui/src/glass/` | A live screen: `body.rs` the proportions of every device, `draw.rs` its flat drawing, `touches.rs` the dots over it, `bar.rs` and `holder.rs` the line under it, `cursor/` the cursors of the agents, the rest scales the picture on Metal and carries the hand |
| `crates/ade-ui/src/agent_look.rs` | How an agent looks: `sign_of(agent id)` gives its colour and shape, and every size and time of its cursor. The one file to change when the visual direction of the cursors is chosen |
| `crates/ade-ui/src/gallery/` | The gallery behind `--gallery` |

## Colour

Read colours from `cx.theme()` or `fill::*` by role. Raw hex lives only in `theme.rs`, `code.rs` (syntax colours) and the ANSI table.

Surfaces form a ladder you can see, so regions separate by tone and borders stay quiet: chrome and code are sunk, the canvas is the work area, cards rise one step, menus and dialogs' lists one more. A person's bubble, the composer and every card rise; code, diffs and the terminal sink.

| Role | Call | Value | Use |
| - | - | - | - |
| Chrome | `theme.sidebar`, `theme.title_bar` | `#0e0e10` | the sidebar with its head |
| Inset | `fill::inset(cx)` (`theme.muted`) | `#0e0e10` | code, the terminal, key caps, the track of a segmented control |
| Canvas | `theme.background` | `#141417` | the window, a page, the session column, the panel |
| Card | `fill::card(cx)` (`theme.group_box`, `theme.secondary`) | `#1c1c20` | cards, grouped rows, the composer |
| Bubble | `fill::bubble(cx)` | `#232328`, half way from the card to the hover fill | what the person said; it has no border, so it never reads as a card |
| Popover | `theme.popover` | `#1f1f24` | menus, the palette, toasts |
| Hover | `fill::hover(cx)` | `#2a2a30` | a row, a tab or a chip under the pointer |
| Selected | `fill::selected(cx)` | `#34343c` | the current row, tab or option, with the text in `foreground` |
| Hairline | `theme.border` | `#2b2b31` | every 1 px line, always written `border_1()` or `border_t_1()` / `border_b_1()` / `border_l_1()` / `border_r_1()`, never `border(layout::HAIRLINE)` |
| Control line | `theme.input` | `#3e3e46` | fields and outline buttons |
| Switch, off | `theme.switch` | `#73737e` | 3.9:1 on the canvas, 3.6:1 on a card; the thumb stays the canvas |
| Scrim | `theme.overlay` | black at 55 % | under every dialog, over the whole window, the sidebar included |
| Text | `theme.foreground` | `#ededf0` | body text |
| Quiet text | `theme.muted_foreground` | `#a0a0aa` | meta, hints, labels (7.1:1 on the canvas, 6.6:1 on a card, 4.8:1 on the selected fill) |
| Accent | `theme.primary`, `theme.ring` | `#2fd3c1` | the working agent, progress, focus and the one primary action |
| Focus ring | `fill::ring(cx)` | accent at 55 % | the border of the focused composer (no blur), the inner ring of the focused search row |
| Keyboard ring | `Keyboard::keyboard_ring` (`theme.ring`) | the accent, 1 px inside | the row, option or segment the keyboard is on; only after a key, never after a click |
| Waiting | `fill::waiting(cx)` | `#e2a646` | what waits for the person: the dot, the question in the sidebar, the counter and the glow |
| Waiting ring | `fill::waiting_ring(cx)` | amber at 55 % | the border of a waiting card and of the Needs you group on Home |
| Idle | `fill::idle(cx)` | `#84848d`, quiet text 80 % over the canvas | the text of a disabled button and shortcut hints (5:1 on the canvas). It is too dim for a lit row: under the pointer it turns into `fill::idle_lit`, the quiet text |
| Status | `theme.success`, `theme.warning`, `theme.danger` | `#6fcf73`, `#e2a646`, `#f07b82` | dots, short words, diffs |

An agent has a sign: a shape and a colour from its id, always the same one (`agent_look::sign_of`). The session's own agent is the turquoise hexagon; a subagent is one of six shapes (square, diamond, triangle, plus, wedge, hourglass) in one of four colours (`#6ea8fe`, `#b794f6`, `#ee86c6`, `#b9d24e`), 24 in all, so two can meet in a colour but are still told apart by the shape, and very seldom in both. None is near amber or the danger red, none is as pale as the person's white dots. Draw it with `Sign::mark(side)`.

Amber is you, turquoise is the agent. To switch the waiting colour, change `fill::waiting` alone. `cargo test -p ade-ui --lib contrast` checks the pairs above, on the hover and the selected fill too: 4.5:1 for text, 3:1 for controls and rings.

Selected is always stronger than hovered. A selected row shows it with its own fill and brighter text, never with a leading bar. Status is never colour alone: a dot comes with a word, or with a tooltip that says it.

## Type

`Type` in `tokens.rs`: `type_heading` 22/28 (page titles, weight 600), `type_title` 16/24 (card and gallery section titles, 600), `type_prose` 15/24 (what a person or an agent says at length), `type_body` 14/22 (text, card and row titles at 500), `type_meta` 13/18 (meta, chips, hints), `type_caption` 12/16 (section labels at 500), `type_code` 13/20 with the mono font (code, paths, branches, figures). The window's base size (theme `font_size`, also the `rem`) is 14 and the mono size 13, so text that sets no size of its own is body. The composer field sets `type_body` itself, because the kit's field writes at `text_sm`. Sentence case. No final period on labels, buttons and titles.

## Spacing and size

`space::S0_5` … `space::S12` = 2, 4, 8, 12, 16, 20, 24, 32, 40, 48. Parts of one control sit closer than related controls, groups closer than sections:

- inside a control or a row: `S1`–`S2`;
- row padding: `S3` horizontally in the sidebar, `S4` in the person's bubble (`S2` vertically);
- card padding: `space::CARD` (`S4`) on every card (Home, permission, question, goal, toast), `space::CARD_GAP` (`S2`) between its lines;
- the composer: `S2` around, with the field's text and the first icon on the line of a card's icon;
- the feed: `GUTTER` (`S8`) on both sides, so marks can hang `HANG` (`S6`) left of the text. The gap before an item comes from `Shape::gap_after`: `S8` before what the person says, `S5` after it, `S4` around a waiting card, `S2` between text and rows, nothing between two rows or two subagents, `S3` otherwise. No line divides the turns;
- between sections of a page: `S8`; between a section title and its card: `S2`;
- page: `page::column()` gives the width (`INBOX_WIDTH` 64 rem, 896 px), `S8` margins, `S4` under the column head and `S8` between blocks.

Heights come from `size`, never from `space`: `KEY` 20 (a number tile), `ROW_SM` 28 (a step in the feed), `ROW` 32, `ROW_LG` 36, `ROW_XL` 40, `SUBBAR` 44, `ROW_TWO` 48 (an active session in the sidebar), `HEAD` 52 (the first line of every column), `ROW_INBOX` 64 (a row on Home). A row of body text is 5 + 22 + 5; two lines are 5 + 22 + 16 + 5; a chip of meta text 5 + 18 + 5; a head 12 + 28 + 12.

Controls use the kit's medium size, the default: do not call `.small()` on a `Button`, an `Input` or a segmented `TabBar`, so a tab bar in a subbar is as tall as the buttons beside it. At the 14 px rem a medium button is 28 px, which sits in a `ROW` 32 group header and next to `ROW_SM` 28 terminal chips without crowding. The theme's base font is 14 px, which is also the window's `rem`, so the kit's sizes come out at 14/16 of their nominal value: medium is 28 px with a 12.25 px label. The only exception is the close button inside a terminal tab, which stays extra small. An icon button at the end of a row takes `space::ICON_EDGE` 6 as its right padding, so its glyph ends on the same line as text with `S3`.

The sidebar reads from top to bottom: the head, Home / Search / New session in one 32 px row frame (12 px inset, 16 px icon, 8 px gap, a shortcut hint in caption at the right), then Pinned, Active and Projects under caption labels, then a foot that never scrolls with Settings and the plan usage ("5h 41%  Week 18%", amber from 80 %). Labels start on the line of the icons, titles on the line after them.

- Active holds every session that works, asks something or has failed checks, in the order of the projects. Failed checks of a session at rest also count as Needs you in the counter and on Home (`HomeKey::of` is the one rule); a session that ended is never here. A session keeps its place when it asks, so ⌘1–9 keep their targets. Its row is `ROW_TWO` tall: the title takes the whole width in body 500, the caption under it says "project · 3/4 · +52 −4", or the question in amber, or "Checks failed" in red.
- A resting session is one 32 px line under its project: the mark, the title in quiet text and the age. One that is ready for review has a green dot and bright text.
- Ended sessions fold under their project into one quiet line `ROW_SM` tall, "Earlier ›" with the count at the right, on the line of the titles. Unfolded it lists them newest first, eight at a time with "Show more", read from the store only then; "Archived" is the last line of it. A click opens the history.
- A session row in the sidebar and on Home has one menu, on right-click and on the ⋯ that replaces the age under the pointer or while the keyboard is on the row: Rename…, Pin / Unpin, then End session for a running one, or Resume and Archive for an ended one, and Delete… last in red.
- A project without sessions is one row and opens its page; groups with sessions keep `S2` around them. The + beside Projects adds one.
- Only one thing is selected at a time: a page, a session or a project.

Widths: `SIDEBAR_WIDTH` 264 (216–360) and `PANEL_WIDTH` 480 (320–760), both `fixed` in the kit's resizable row, so a resized window or a revealed panel changes only the session column, the session column `CONTENT_WIDTH` 52 rem (728 px), the minimum window 880 × 640. The session's title takes all the room its header has left.

## Column heads

There is no title strip. Each column starts with a `column_head::column_head` of `HEAD` 52 px, so the sidebar's head, the session header and the panel tabs share one line. The head holds a kit `TitleBar` behind its contents: every empty part moves the window and a double click zooms it, while a press on a control stays with the control. `Rule::Ruled` draws the hairline under the session header and the panel tabs; the sidebar and the pages take `Rule::Open`, and a page fades out under its head (`column_head::fade`).

The traffic lights sit in the leftmost head at 19, 19 (`layout::TRAFFIC_LIGHTS`), with `LIGHTS_ROOM` 86 px kept free (12 in full screen). `column_head::sidebar_row` puts the sidebar toggle after them and the counter at the right edge. When the sidebar is hidden, `column_head::row` gives the centre head the same room, the toggle and the counter.

The counter "N need you" is an amber button with the same number as the headline of Home. It runs `NextNeedsYou` (⌘⇧A): the next session that asks or has failed checks, and only when there is none, the next one ready for review. In a narrow sidebar or session header it shrinks to a bell and the number.

## Adapting to the window

The window keeps the middle column at least `layout::CENTER_MIN` 440 wide. Which side columns show is decided in one place, `cockpit::fit` (`cockpit/frame.rs`), from the window's width, the measured widths of the sidebar and the panel, and what the person asked for:

- both fit: the sidebar, the middle column and the panel;
- both asked for but they do not fit (under 264 + 440 + 480 = 1184 with the default widths): the column the person opened last stays and the other folds. The panel wins by default, because it holds the work (changes, preview, terminal); opening the sidebar while it is folded keeps the sidebar and folds the panel instead, and opening the panel again swaps back;
- a folded column comes back by itself when the window is wide enough again. A column the person hid stays hidden at any width;
- the panel alone gives way too: it is never wider than the window less `CENTER_MIN`, and its own width comes back with the room (`Shell::widest_panel`).

A maximized terminal belongs to its session and its tab: ⌘L, another session, another panel tab and a new session bring the chat back, and ⌘J and ⌃\` hide it like the panel it is. When one of these two keys hides the terminal that had the keyboard, the message box gets it.

The sidebar is hidden and shown with the ghost button after the traffic lights (`PanelLeftClose` / `PanelLeftOpen`) or ⌘B; the panel with the button at the right of the session header or ⌘J. The tooltips say Hide or Show for what the button does now, whether the column was hidden by the person or folded by the window. A panel revealed for the first time opens at `PANEL_WIDTH`, not at its minimum. The window's place, the two widths, what was hidden, the pins and the folded groups come back after a restart (`layout.json` beside `settings.json`, written after `SAVE_DELAY`); a missing or unreadable value, or a window no screen would show, takes the default.

Inside the session column the composer's measured width (`composer::room`) also drives the header and the subagent rows, so one width decides all three:

| Room | Composer | Header | Subagent row |
| - | - | - | - |
| Roomy, from `COMPOSER_ROOMY` 600 | every label, "15k / 200k" | the facts with their words | task, type, steps, time, state |
| Snug, from `COMPOSER_TIGHT` 460 | no Goal label, the share alone: "7%" | the Checks dot keeps its word in a tooltip | as Roomy |
| Tight, under 460 | icons, no carets; Compact carries the share itself; no Goal while Stop shows or a goal is being written | the status is a dot with its word in a tooltip | no type and no steps |

The composer takes off its width what else has to fit in its row before it picks a line of the table: Stop, Compact and a mode longer than Auto. Nothing in the row is ever cut off; if words still do not fit, the mode's label ends in an ellipsis and its tooltip says it whole.

The title and the place under it truncate at their end; the header's buttons never shrink. With the sidebar hidden the header counts `layout::CORNER_ROOM` 180 px less room, because the traffic lights, the toggle and the counter move into it.

Home drops the track of the step meter and keeps the figures when the centre is narrower than `INBOX_ROOMY` 840.

Height: under `layout::SHORT_WINDOW` 760 the pinned task checklist opens folded to its header, so the feed keeps room; once the person opens or folds it, their choice holds.

## Radius

`radius::SM` 4 for key caps; `radius::MD` 6 for rows, buttons, fields, chips and tabs; `radius::LG` 8 for cards, code blocks and panels; `radius::XL` 12 for the composer, the person's bubble, a card that asks and every dialog. The kit's own `radius_lg` is 8 (`theme.rs`), because its segmented tabs use it too and 12 would turn them into pills; dialogs and the palette therefore set `.rounded(radius::XL)` themselves. An inner radius is the outer one minus the gap.

## Depth and light

The window is flat: the ladder of surfaces separates its parts. No shadows.

- `glow(fill::waiting(cx))`: what waits for you, the Needs you group on Home and a permission, question or plan card that is not answered. It is the only glow in the window: buttons, the focused composer and goal mode have none.
- `halo`: only the mark of a working agent above the composer. Lists use `widgets::list_mark`, which breathes without it.
- One ring opacity, `RING_ALPHA` 0.55, through `fill::ring` and `fill::waiting_ring`.

## Motion

`motion::FAST` 120 ms for hover fills on navigation rows and cards (through `motion::hover_fill`, so one list never mixes two speeds). Dense rows in the feed and the side panel (feed steps, question options, diff lines) change fill at once, as the kit's buttons do, and always with `fill::hover`. `BASE` 180 ms for rows that arrive and groups that open, one shared 40 ms clock (`STEP`) for everything that repeats, `EMBERS` and `SHIMMER` 2.4 s, `VERB` 3.2 s. Reduce motion leaves only state changes.

## Icons

- Lucide from the kit, outline: `row_icon` 16 in rows, `inline_icon` 14 inside text; quiet by default, full contrast on hover or selection.
- Each kind of action has its own glyph (`marks::tool_icon`).
- The agent is the embers mark: `widgets::agent_mark` in headers, `widgets::list_mark` (no halo) through `signal::mark` in lists. A Shell session shows `SHELL_ICON`. Never `Sparkle` or `Sparkles`.
- A project shows its stack as the brand's own colour logo, the one exception to "one outline icon set": `brands::stack_mark` without a tile, 16 px in the sidebar and in a project row on Home and 14 px before a project's name in a session row, `brands::stack_tile` on a `TILE` 40 px tile with a `LOGO` 28 px logo in the project header, the same 16 px mark in the palette and in the project list of the New session dialog; `brands::command_icon` is the single-colour silhouette for a place that takes only a mono `Icon`. Marks shaped like an app icon (Swift, Xcode, the Go plate) fill the tile themselves, so there is never a tile inside a tile. Every file is trimmed to its mark, so a logo fills the slot by its larger side; wide wordmarks stay short. The files come from devicon (MIT) and simple-icons (CC0) (`assets/brands/NOTICE.md`); logos that vanish on the dark canvas are recoloured there. A composite stack shows its client first, then the web framework, the server framework, the language; two parts of one kind keep the order of the stack. A project without a stack keeps the outline folder.

## Components

| Need | Use |
| - | - |
| A page | `page::column()` + `page::title(text, Some(page::subtitle(..)))` |
| A section on a page | `page::section(title, count)`, body 600 with a quiet count, then `surface::grouped(rows, waiting, cx)` `S2` below: one card, rows split by hairlines, the first and the last row rounded with it. `page::block(title, rows, cx)` does both; `page::noted_block` adds a line in meta under the title and actions at its right. `widgets::section_label` stays for small groups inside the panel |
| A setting | `page::setting(name, hint, control, cx)`: at least `ROW_TWO` 48, `CARD` at the sides, the name in body over a hint in caption without a final period, the control at the right edge. Settings are New sessions, Claude Code, Terminal, Notifications and motion, Shortcuts, in this order; the shortcuts stand in two columns of `ROW_LG` rows with key caps |
| The project page | the logo tile, the name, the path under the home folder as `~`, then Run (outline, in the latest session of the project) and New session (primary). Its tabs use the same section cards. A form row has its field in the right 56 %; what a form says about itself stands under the card at the left, Cancel and Save at the right. Commands and checks that wait for an approval are a `waiting_card` |
| Home | The headline answers "does anything need me": "2 sessions need you", else "1 session is ready for review", and "Nothing needs you" only when the Waiting count is zero too, with "3 working · 1 ready for review · 4 projects" under it, which never repeats the headline; All / Waiting and New session (plain primary) on the headline's line. Sections in the order Needs you, Working, Ready for review, Idle, Projects. A row is `ROW_INBOX`: the mark, the title over "project · what happens now", then lanes that never move: steps (`LANE_STEPS` 132, or `LANE_COUNT` 64), diff (`LANE_DIFF` 96), action or age (`LANE_ACTION` 72). Answer is amber, Review and Open are outline. The step meter unfolds the rail inside the row. With no project at all Home shows the embers, one sentence and Add project |
| A choice between two to four views | `segmented::segmented(id, segments, selected, pick, cx)`: an inset track with a hairline, `ROW_SM` tall, the choice raised on the selected fill; a `Segment` may carry a count. `segmented_lane` fills the lane of a form, and `Segment::missing(Some(why))` turns a choice off and says why beside its name ("not installed"). It keeps the kit's tab roles and arrow keys (`base::Tabs`). With one view there is no control at all |
| A card | `.card(cx)` from `surface::Card`: `CARD` padding, `LG`, hairline, card surface. A card that waits for the person is `.waiting_card(waiting, cx)`: the amber ring and the glow while it waits, a plain card after. A toast sets `.bg(theme.popover)` after it |
| What an agent asks | `session/cards`: one `frame` for a permission, a question and a plan: `waiting_card` with `XL` corners. The title says the wish in plain words ("Claude Code wants to run a command") with the mark centred on its first line; the subagent's task and the path sit under it on the title's line; then one warning line per note, the whole request (a command, a diff or a plan in `type_prose`) in a `reader` no taller than `size::ASKED` / `size::PLAN` or 0.36 of the window, "N lines · scroll to read to the end" when it scrolls, one optional field whose words go back with a denial, then one quiet line that says in plain words what Allow always will change and for how long, then the buttons at the right edge, secondary first and the primary last. Options of a question are `ROW_LG` rows with a `KEY` number tile under the title's mark; the chosen one takes the selected fill. A cut request says how many characters are not shown and offers Show in terminal. Control and bidirectional characters are spelled out (`ade_core::revealed`), never drawn. They are one Tab stop: arrows walk and choose, a number chooses, Enter on a chosen option sends it. ⌘⇧A scrolls to the card and puts the keyboard on it, the next press goes to the next card of the session; after an answer the keyboard is back in the message box. A request nobody answered for an hour goes to Claude Code's own dialog: its card keeps the request, loses the field and the answers, says "The answer is now given in the terminal" and offers Answer in terminal; a question does the same. An answered card is one row of the feed; the card of a subagent waits in the main flow and, once answered, goes among the steps of its block |
| A list row | `surface::list_row(id, selected, window, cx)`: `ROW` 32, `S3` sides, `S2` gap, `MD`, the selected fill or the hover fill fading over `motion::FAST`. `row_frame()` is the same shape without state, for samples |
| An action | kit `Button`, always with a variant: `primary` only for the commit that Enter runs, `outline` for a clear boundary (empty states, secondary decisions), `ghost` for toolbars, `warning` (amber on a tint) only to answer what waits for the person: the counter and Answer, `danger` for destruction. The kit's default (no variant) is not used |
| An action without a label | `Button::new(id).ghost().icon(..).tooltip(..)` |
| Secondary commands | a `dropdown_menu` behind a visible trigger; a destructive item gets `.danger()` and an ellipsis if it asks first |
| A status | `status_chip`, `gate_chip`; a bare dot only with a tooltip that says the word. A working session shows one signal, its breathing embers, so its chip is the word Running without a dot |
| A diff | `code::code_block` with `detail::diff_lines` in the feed and in requests, `code::diff_cell` in the panel: the same look everywhere. One number column (the new line, or the old one of a removed line) as wide as the longest number of the file, the sign in a lane of its own (`size::SIGN`), the 2 px stripe at the very edge and the 10 % tint across the row. Side by side, each half has its own number. A long line wraps between words and hangs two columns under its own indent; a word breaks only when it is longer than the line, after its punctuation first (`code/wrap.rs`). A hunk is one quiet `ROW_SM` line in the UI font: the function it is in, else "11 unchanged lines", "New file", "Deleted file", and never the raw `@@` |
| The Changes tab | files edge to edge on the canvas, their code sunk. The head of a file is `ROW_XL`: the name whole in body 500, the folder after it in meta and cut from its start, `staged` in green, the figures, Viewed, then ⋯ with Stage and Discard changes…. A name longer than its room is cut in the middle, and the tooltip has the whole path. The head of the file being read stays pinned to the top. A file marked Viewed folds and goes quiet. What cannot be shown says so in one line (binary, over 1 MB, moved from). A hunk's undo is a quiet icon at the end of its line. The footer is one block: the standing with a dot, "4 files" or "2 of 4 viewed", the figures and the layout switch; the commit message; the branch at the left and Merge · Open PR · Commit at the right. Without a repository the footer is one line that says so, with no dead buttons |
| A live screen | `glass::Screen`, one entity per device or page. The body is flat: one solid bezel (`fill::bezel`), one outline in the control line, the island, notch, hole or home button, side buttons as plain 2 px marks. No gradients, shadows, metal or glass. Its proportions come from the device's own files when the source knows them, otherwise from one table (`glass/table.rs`) as shares of the short side of the screen; an unknown model gets a plain body with its real aspect, a page only the outline. The outline is the accent, 2 px, while the keyboard goes to the screen, and the line under it says "Keys go to the screen, Esc leaves it". That line (`ROW`, meta) holds a dot with one word (Starting, Live, Still, Lost, Closed), the source when it is not the best one with the reason in its tooltip, then the buttons the device has: Home, Lock, Back, Recents, Turn; with three screens or more they fold into ⋯. A touch is a plain white dot (`fill::finger`, 22 px) that goes over `motion::FAST` after the lift; with Option held two dots mirror each other, with Shift too they move together. A lost or closed screen keeps its last picture under a card with the reason, and Restart when it does not come back by itself |
| Who has the screen | In the line under every live screen, always: the sign of the agent that acts with its name (`qa`, or Agent for the session's own), or a white dot with You. Beside it one small button: Take over, and Give back while the person has it. A touch, a key, the wheel or a button of the device takes the screen by itself for 6 s of quiet, Take over for 60 s. The agent's acts wait up to 4 s in that time ("You, the agent waits") and are then refused in words; reading the screen stays allowed |
| An agent's cursor | `glass::Cursors`, an overlay entity under the person's dots, one arrow per agent in its colour with a 1.5 px edge in the canvas colour. It bends slightly on its way (120 to 260 ms by distance, at most 50 ms more once the answer is there), frames the element (2 px, 3 px outside it, gone when the act lands or the screen under it changes), presses with one ring, draws a swipe as a line with a head, types letter by letter in its label. The label is a popover chip with the sign and at most five words, "Tap Sign in" and then "Tapped Sign in"; it stays inside the picture, clear of the element and of other labels, green with a tick after a passed check, red with a cross after a failed check or act, then with the reason. After the words the cursor rests with its sign alone and leaves after 6 s. Flat: no glow, no shadow. Reduce motion: it is simply there. It asks for frames only while something moves |
| Added and removed lines | `diff_stat`, coloured in headers, quiet in lists |
| Code | `code::code_block`: inset surface, hairline, `LG` |
| A notification | `toasts::push(Toast::info / warning / error(..))`: a column at the top centre of the middle column, `S2` under its head, with `S2` between cards, newest first, three at most, so it never covers the panel or the header's buttons. A note about a session is not toasted on Home or while the sidebar is in sight, because its row and the counter already say it. Card: `CARD` padding, `LG`, popover surface, the control line as its border; the tone's icon on the title's line, the title in body 500, the message in meta (body when there is no title), a close button. Info leaves by itself after 6 s, a note about a session (`about_session`) after 10 s, since the sidebar and the counter still say it; an error stays until closed. A failure that would otherwise only reach the log (hooks not installed or removed, history not read, a touch lost on the way to the device) is an error toast that says what to do, with a key so it never piles up; the same touch failure is said once. A toast about a session goes when that session is opened, no longer waits or leaves Usta, and an open session gets none (`toasts::of_session` is its key). Whatever floats keeps the click it gets: a toast, the jump button and a pinned head take `block_mouse_except_scroll`, so the wheel still scrolls the feed; the command list and an open context menu take `occlude`. OS notices still go through the kit with `NotificationDelivery::System` |
| A disabled button | `.idle(cx, disabled)` from `widgets::Idle`: text in `fill::idle`, the outline in `theme.border`; filled variants use `.idle_solid(cx, ..)`, which adds the hover surface in place of the turquoise or red tint. Never `.disabled(..)` alone |
| The queue | while the agent works, Enter puts the message in a queue right above the status line and ⌘Enter (Ctrl+Enter off the Mac) sends it at once. A card: "Queued, sent when Claude Code finishes" in quiet meta, then a `ROW` per message: the Clock icon, the text on one line, a ghost X to take it out (`queue::queue_row`, `queue::queue_list`). The first one goes when the session stops working and the composer could send, the next only after the agent has worked again or 3 s have passed; the goal card notices a queued `/goal` or `/clear` as it goes |
| Earlier prompts | ↑ in an empty composer brings back the previous prompt of the session, more ↑ goes further back, ↓ comes forward and ends on an empty box. Editing the text or moving the cursor gives the arrows back to the text; the command list keeps them while it is open |
| Jump to the latest | while the feed is scrolled away from its end, one small round outline button (ArrowDown, popover surface) floats centred at the bottom of the feed; it scrolls to the end and follows again. Hidden while following. Opening a row holds that row still instead of following, so the button appears when what opened reaches below the edge; the feed follows again once its end is in view |
| The git note | what a git action said, above the footer, in meta with a close button. After a discard or a hunk revert it also has an outline Undo, which puts the text and its staging back; if the file changed since, nothing is touched and a toast says where the old text is kept |
| The status line | a `ROW` right above the composer that keeps its room when it is empty, so the composer never moves. While the agent works: the embers hanging in the margin, the verb, the clock, then the activity, truncating. While only subagents work it says that instead of a verb: "2 subagents are working". Resume and the silent-agent note take the same place. The plan usage lives in the sidebar's foot |
| Context | `usage::context`: quiet "14k / 200k" in the composer's row of controls, the share alone in a narrower composer, with "Context 7% full" in a tooltip. From 70 % it turns amber and Compact stands before it; in a Tight composer the two are one amber button, "85%" |
| Composer controls | `+` (Mention files, the commands with their `/text` in mono, then Clear the conversation… in red behind a confirmation), the permission mode, the model, the effort chip, then the context, Goal (ghost, selected in goal mode), Stop while the agent works (outline, Square icon; Escape in the composer does the same when nothing else takes it, ⌘⇧. from anywhere; one ESC to the terminal, never twice within a second and never over an open card) and Send. When the composer is narrower than `width::COMPOSER_ROOMY` 600 the Goal label goes; under `COMPOSER_TIGHT` 460 the model and effort keep only their icons and every caret goes. The permission mode keeps its label at every width, since Auto lets the agent act on its own; `+`, Stop and Send never hide. A command that cannot go (a card waits, the agent is not running) keeps its text in the box. Keys, as in Claude Code desktop: ⌘⇧M switches to the next permission mode the session offers, ⌘⇧I to the next model (`/model`), ⌘⇧E opens the effort slider; they do nothing while the composer's buttons are disabled |
| The effort chip and slider | the chip shows five notches (`size::NOTCH` 3 wide, 4 to 12 tall) filled in foreground up to the level (idle while the chip is disabled), then the level's name. It opens a `width::POPOVER` 288 popover above it: caption Effort with the model, the level in `type_title` 600 in foreground (it fades only while it passes between stops), its hint in meta, or, after the arrows, a `warning` dot and "Not applied yet", a `size::TRACK` 4 track (quiet text 30 % over the popover) filled in the accent, five stops, a `size::THUMB` 16 thumb in `foreground` with a 2 px popover ring, Low and Max under the ends, the keys in caption. The level glides over `motion::BASE` (`transition`), and the label fades as it passes between stops; Reduce motion jumps. A click or a released drag applies at once (`/effort <level>`); ← → Home End preview and the hint says "Not applied yet"; Enter applies; closing without Enter keeps the applied level. The level is the session's own (`TaskSession.effort`): set when the session starts, changed here or by what Claude Code reports, kept after a restart. A level Usta has not seen opens with no stop chosen: "Not known" as the title, "Choose a level to apply it", no thumb, nothing lit, and Enter sends nothing; the arrows start from Medium. A model without `xhigh` (Opus 4.6, Sonnet 4.6) gets four stops and four notches (`slash::Scale`) |
| The command list | typing a bare `/word` opens it right above the composer, as wide as the composer: popover surface, hairline, `XL`, `S1` padding; rows `ROW_LG` 36 with the icon, the name in body 500 and the `/text` in mono meta; the chosen row in `fill::selected`; Clear sits last behind a hairline in red; a caption with the keys at the bottom. It matches the command's start first, then the start of a word in its name. ↑ ↓ choose, Tab runs the chosen row; Enter runs it only when the text starts a command name or a row was chosen with the arrows, otherwise Enter sends the text as written (`/context` never becomes `/compact`); Escape closes and keeps the text; Goal enters goal mode, Effort opens the slider, Clear asks first |
| Goal mode | the composer's whole border in `theme.primary`, without a glow, even without focus; a strip on top with the Target icon, "Goal" in the accent, a quiet one-line explanation and Cancel; the placeholder "Describe what done means…"; Send becomes "Start goal" (primary with the Target icon), disabled until something is written and over 4,000 characters. Escape, Cancel or Goal again leave it. A goal being written stays with its chat as a goal |
| Task steps | `steps::rail` and `steps::meter`. The meter is a `width::METER` 64 track (`TRACK` tall, the track mix of the canvas) filled with the accent up to the done share, then "done / total" in meta; the share glides over `motion::BASE`. The rail draws each task as a `ROW_SM` row with a node in an `ICON`-wide column: a done task is an accent `DOT`, the current one a `size::NODE` 10 accent ring with the title in foreground 500 and the agent's current activity under it in meta, a pending one a hollow `DOT` with its title in `fill::idle`. The hairline between two nodes is lit once the lower node is reached. Only what the agent reported is drawn: no step owners, retries or priority. On Home the meter and a chevron fold the rail into the card (`Reveal`, click, not hover, so the list does not move under the pointer); in a session it is the Tasks block, which leaves the activity out while only subagents work |
| The goal card | under the task list, a plain `card`: an active goal does not wait for the person, so its border is the hairline and the accent is only on the Target icon and the word "Active"; Target icon, Goal, "Active" and "12 min" ("just now" in the first minute), then Status (ghost with the Info icon, sends `/goal`) and Stop (outline, sends `/goal clear`); the condition in body, two lines at most. It shows only what Usta saw: that the goal was sent and how long ago. It goes when Stop, `/clear` (any name), `/reset` or `/new` is sent, when Claude Code reports a `/clear` typed in the terminal (`SessionStart` with `source: "clear"`), or when the agent stops |
| A dialog | `dialogs::form` for a form (`DIALOG_WIDTH` 520) and `dialogs::ask(Question { .. }, window, cx, answered)` for a question (`ALERT_WIDTH` 420): popover surface, `XL`, `S5` padding, no X, Cancel as ghost and the answer at the right edge. The title names the decision, the button names the result ("Discard changes", "Quit Usta"). `dialogs::ask_for_name` is the same question with a field, for a new name. A question opens with the focus on its answer (or in its field), so the ring shows what Enter does, and Enter on Cancel cancels. While a dialog is open, the window's own keys wait (`shortcuts::on`). A dialog with a form sets `on_ok`, because Enter anywhere in it but on a list button (which opens its list) or a segment is Confirm; the button that commits has the focus when the dialog opens. While its work runs, `on_cancel` returns false, so it cannot be left halfway |
| A choice of one from a few | `choice::choice(id, fit, current, &ALL, T::label, pick)`: an outline button with the current value in meta and a caret, the list with a check mark. `Fit::Column` is `width::CHOICE` 128, so the choices of a card share both edges; `Fit::Lane` fills the lane of a form |
| Nothing to show | `widgets::empty_state(title, note, action, cx)`: what is missing in body 500, one line in meta on why or what to do, and at most one `outline` button. There is one Run on the screen: in the empty state while nothing runs, in the strip above the preview otherwise |
| A long prompt | over 14 rows the bubble shows the first 11 and "Show all 301 lines ›" (characters for a single line); the open one ends in "Show less ⌄". Over 60 rows it opens in a page of half the window that scrolls inside the bubble and draws only what is seen |
| Who speaks in the feed | an icon, not a word, and never a line of its own: the agent's resting mark hangs in the left margin on the first line of its reply, a quiet `CircleUserRound` stands left of the person's bubble, each with its name in a tooltip. Both speak in `type_prose`. A question card leads with the question mark icon, Question in its tooltip. Text stays for actions and states |
| A step in the feed | `rows::line`: `ROW_SM` in quiet meta, the glyph of its kind on the line of the text, a label, the target in mono and foreground, a note; the hover fill reaches `S2` past the text. The label never shrinks, the target truncates first, the note keeps up to `NOTE_SHARE` of the row. A joined row stays neutral and says "1 failed" in red; a single failed step has a red glyph and its reason. A check reads "Check tests · passed · 14 passed" with a green or red shield. An answered card is the same row, with the person's answer in foreground |
| A subagent | `subagent::header` in `subagent::stacked`: neighbours join into one card with hairlines between them. The Bot glyph, the task in body 500, the type in quiet meta, then lanes that never move: steps (`width::STEPS`), time (`width::FIGURE`), the state (embers, an amber dot, a green check, a red cross, a quiet minus with its word in a tooltip), the chevron. One quiet line under the task: what it does now, "Waits for your answer" in amber, or the first sentence of its report. A click unfolds its steps under a hairline from the glyph, and the report below them in Markdown, in a `reader` when it is longer than three lines; the first sentence folds away meanwhile. A launch that returned at once is not an end: only a report, a failed launch or an error is. One that never reported reads "Ended without a report" once the session rests. Its cards wait in the main flow and join its steps once answered; "1 denied · " then leads the quiet line |
| The New session dialog | one label lane (`width::LABEL` 96), every control across the rest. First Project (logo, name, quiet folder) and Agent (segments), then Model with Effort beside it and Permissions, then Runs in with Branch and Setup under it for a new worktree, then the Orchestrator switch under a hairline; `S2` between rows, `S4` between groups. The footer says where it runs. On a project page the dialog opens with that project |
| The terminal's tabs | a `ROW_LG` strip on the canvas; the open tab takes the terminal's own inset surface and loses its bottom line, so it reads as one piece with the terminal. No strip above an empty state |
| The command palette | `PALETTE_WIDTH` 640 on the canvas, so the chosen row stands out; sessions that need you first, each with its mark, its project and its state at the right (`LANE_STATE`), projects with their logo and folder, commands with their key caps (the first key a command has) |
| Text in a row | a name, a path, a command, an output line or a label from outside never pushes its row: it gets `min_w_0().truncate()` (or wraps with `min_w_0()` in a card), and what must stay whole beside it is `flex_none`. A name beside other meta also gets a `max_w` (`width::NAME`, a terminal tab `width::FIELD`, a command row's note `width::NOTE`). A button with outside text (the project picker, Set a dev command) may shrink (`flex_shrink_1().min_w_0()`): the kit ellipsizes its label. Quiet diff figures over 999 read 1.2k |
| The git actions of a session | Merge (outline) · Open PR (outline) · Commit (primary), at the right edge, the same in every place; not shown where there is no repository |

## Keys

One command, one key, the same in the palette, the app menu and Settings (`shortcuts::commands`). Where a popular editor already has a key for the same idea, Usta takes it, so the hands do not have to learn a second map:

| Keys | Command | From |
| - | - | - |
| ⌘K, ⌘⇧P, ⌘P | Command palette (sessions, projects, commands) | Linear and Zed, VS Code, Cursor |
| ⌘1 … ⌘9 | The first to ninth session in the sidebar's order | browser and editor tabs |
| ⌃Tab, ⌘⇧] / ⌃⇧Tab, ⌘⇧[ | Next / previous session | browsers, VS Code |
| ⌘⇧A | Next session that needs you, with the keyboard on its open request | Usta |
| ⌘⇧F | Search the sessions (shows the sidebar first) | VS Code, Zed |
| ⌘B | Show or hide the sidebar | VS Code, Cursor, Zed |
| ⌘J | Show or hide the side panel | VS Code, Cursor |
| ⌘⇧G, ⌘⇧V | Changes, Preview | VS Code's source control |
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
| A card that asks | see "What an agent asks" |

A click on a row never takes the keyboard from where it was, so typing goes on in the message box.

## Words

Nouns for places (`Home`, `Settings`), verbs for commands (`Commit`, `Open the terminal`), short phrases for states (`Needs you`, `Checks passed`). One wording for one action everywhere. An ellipsis (`…`) on a command that opens a dialog or asks for more. No "Are you sure", no "successfully".

## Open

From the audits of 2026-12-20 (`team/projects/usta/design-system-20261220/`), not done yet:


From design pass 2 (`team/projects/usta/design-pass-2/`, research in `docs/research/agent-ide-review.md`):

- labelled buttons still write at the kit's `text_sm` (12.25 px); `.large()` would give body size at the same height but changes every button;
- the goal card cannot yet say Achieved or Failed: the transcript's `goal_status` record is not documented (see `docs/PROGRESS.md` → Open questions);
- from the acceptance (Aigerim, Polina), not done: the goal-mode hint line may go once the mode is known; the model keeps its label down to a narrower composer;
- from the review (Ruslan): a typed command that starts a listed name (`/security`) still runs the listed one on Enter, as Claude Code's own completion does;
