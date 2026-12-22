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
| `crates/ade-ui/src/fill.rs` | Colour roles that the kit has no name for: hover, selected, waiting ring, idle |
| `crates/ade-ui/src/toasts.rs` | The toast column: in-app notices, one per card, newest first |
| `crates/ade-ui/src/page.rs` | The page column and the page title |
| `crates/ade-ui/src/surface.rs` | The card (`Card::card`, `Card::waiting_card`) and the list row (`list_row`, `row_frame`) |
| `crates/ade-ui/src/widgets.rs` | Small shared pieces: icons, dots, status chips, diff stats, section labels, mono text, the lit primary button |
| `crates/ade-ui/src/embers.rs` | The agent mark, breathing on a canvas or resting as an icon |
| `crates/ade-ui/src/marks.rs` | Which glyph a stack, an agent and a kind of action gets |
| `crates/ade-ui/src/brands.rs`, `crates/ade-ui/assets/brands/` | Stack logos: which logo a stack shows, the mark and the tile |
| `crates/ade-ui/src/code.rs` | Code blocks and diff lines |
| `crates/ade-ui/src/gallery/` | The gallery behind `--gallery` |

## Colour

Read colours from `cx.theme()` or `fill::*` by role. Raw hex lives only in `theme.rs`, `code.rs` (syntax colours) and the ANSI table.

| Role | Call | Value | Use |
| - | - | - | - |
| Canvas | `theme.background` | `#111113` | window, cards |
| Chrome | `theme.sidebar`, `theme.title_bar` | `#151517` | sidebar, title bar |
| Surface | `theme.muted`, `theme.secondary`, `theme.popover` | `#18181b` | code, the user's bubble, composer, menus |
| Hover | `fill::hover(cx)` | `#1d1d21` | a row, a tab or a chip under the pointer |
| Selected | `fill::selected(cx)` | `#26262b` | the current row, tab or option, with the text in `foreground` |
| Hairline | `theme.border` | `#232327` | every 1 px line, always written `border_1()` or `border_t_1()` / `border_b_1()` / `border_l_1()` / `border_r_1()`, never `border(layout::HAIRLINE)` |
| Control line | `theme.input` | `#2a2a2f` | fields and outline buttons |
| Segmented track | `theme.tab_bar_segmented` | `#2a2a2f`, the control line | the track of segmented tabs; the kit draws the selected tab in the canvas, so it reads as a cut-out (1.33:1 against the track, was 1.07:1) |
| Scrim | `theme.overlay` | black at 55 % | under every dialog, over the whole window, the sidebar included (the kit's 20 % left the sidebar and the canvas looking undimmed) |
| Text | `theme.foreground` | `#ececee` | body text |
| Quiet text | `theme.muted_foreground` | `#8c8c95` | meta, hints, labels (5.7:1 on the canvas) |
| Accent | `theme.primary`, `theme.ring` | `#2fd3c1` | focus, the commit that Enter runs, the working agent, glow |
| Waiting ring | `fill::ring(cx)` | accent at 55 % | the border of what waits for you and of the focused composer |
| Idle | `fill::idle(cx)` | `#6d6d74`, quiet text 75 % over the canvas | the text of a disabled button (3.7:1), through `widgets::Idle` |
| Status | `theme.success`, `theme.warning`, `theme.danger` | `#6fcf73`, `#e2a646`, `#e5636b` | dots, short words, diffs |

Selected is always stronger than hovered. A selected row shows it with its own fill and brighter text, never with a leading bar. Status is never colour alone: a dot comes with a word, or with a tooltip that says it.

## Type

`Type` in `tokens.rs`: `type_heading` 22/28 (page titles, weight 600), `type_title` 16/24 (card and gallery section titles, 600), `type_body` 14/22 (text, card and row titles at 500), `type_meta` 13/18 (meta, chips, hints), `type_caption` 12/16 (section labels at 500), `type_code` 13/20 with the mono font (code, paths, branches, figures). The window's base size (theme `font_size`, also the `rem`) is 14 and the mono size 13, so text that sets no size of its own is body. The composer field sets `type_body` itself, because the kit's field writes at `text_sm`. Sentence case. No final period on labels, buttons and titles.

## Spacing and size

`space::S0_5` … `space::S12` = 2, 4, 8, 12, 16, 20, 24, 32, 40, 48. Parts of one control sit closer than related controls, groups closer than sections:

- inside a control or a row: `S1`–`S2`;
- row padding: `S3` horizontally in the sidebar and the task list, `S4` in the user's bubble (`S3` vertically);
- card padding: `space::CARD` (`S4`) on every card (Home, permission, question, goal, toast), `space::CARD_GAP` (`S2`) between its lines;
- the composer: `S3` around the field, `S2` under the row of controls and between them;
- between turns of the feed: `S6` above the hairline, `S4` below;
- between sections of a page: `S8`; between groups on Home: `S8`;
- page: `page::column()` gives the width (`INBOX_WIDTH`), `S8` margins and `S8` between blocks.

Heights come from `size`, never from `space`: `ROW_SM` 28, `ROW` 32, `ROW_LG` 36, `ROW_XL` 40, `SUBBAR` 44, `BAR` 48. A row of body text is 5 + 22 + 5; a chip of meta text 5 + 18 + 5; a bar 10 + 28 + 10.

Controls use the kit's medium size, the default: do not call `.small()` on a `Button`, an `Input` or a segmented `TabBar`, so a tab bar in a subbar is as tall as the buttons beside it. At the 14 px rem a medium button is 28 px, which sits in a `ROW` 32 group header and next to `ROW_SM` 28 terminal chips without crowding. The theme's base font is 14 px, which is also the window's `rem`, so the kit's sizes come out at 14/16 of their nominal value: medium is 28 px with a 12.25 px label. The only exceptions are the sidebar search field, which sits on the nav column, and the close button inside a terminal tab, which lives in a chip and stays extra small.

A sidebar session row has one slot on the right, exactly `width::ROW_META` 64 px wide and right-aligned, so every title truncates at the same place whatever the slot says. It holds one signal: a Needs you dot (amber) or a failed-checks dot (red) with the age, each dot with its word in a tooltip; otherwise the diff, or the age when nothing changed. Passing checks are not shown in the sidebar, the session header and Home say them.

Widths: `SIDEBAR_WIDTH` 264 (216–360) and `PANEL_WIDTH` 440 (320–760), both `fixed` in the kit's resizable row, so a resized window or a revealed panel changes only the session column, the session column `CONTENT_WIDTH` 52 rem (728 px), the minimum window 880 × 640. A session title keeps at least `width::NAME` 184 px; the branch and worktree beside it give way first.

## Adapting to the window

The window keeps the middle column at least `layout::CENTER_MIN` 440 wide. Which side columns show is decided in one place, `cockpit::fit` (`cockpit/frame.rs`), from the window's width, the measured widths of the sidebar and the panel, and what the person asked for:

- both fit: the sidebar, the middle column and the panel;
- both asked for but they do not fit (under 264 + 440 + 440 = 1144 with the default widths): the column the person opened last stays and the other folds. The panel wins by default, because it holds the work (changes, preview, terminal); opening the sidebar while it is folded keeps the sidebar and folds the panel instead, and opening the panel again swaps back;
- a folded column comes back by itself when the window is wide enough again. A column the person hid stays hidden at any width.

A maximized terminal belongs to its session and its tab: ⌘L, another session, another panel tab and a new session bring the chat back, and ⌘J and ⌃\` hide it like the panel it is. When one of these two keys hides the terminal that had the keyboard, the message box gets it.

The sidebar is hidden and shown with the ghost button at the left of the title bar (after the traffic lights on the Mac, `PanelLeftClose` / `PanelLeftOpen`) or ⌘B; the panel with the button at the right of the session header or ⌘J. The tooltips say Hide or Show for what the button does now, whether the column was hidden by the person or folded by the window. A panel revealed for the first time opens at `PANEL_WIDTH`, not at its minimum.

Inside the session column the composer's measured width (`composer::room`) also drives the header and the status line, so one width decides all three:

| Room | Composer | Header | Status line |
| - | - | - | - |
| Roomy, from `COMPOSER_ROOMY` 600 | every label | title, place, diff, Checks with its word, status | thinking line, Context bar with its word, tokens, 5h and Week |
| Snug, from `COMPOSER_TIGHT` 460 | no Goal label | the Checks dot keeps its word in a tooltip | as Roomy |
| Tight, under 460 | icons, no carets | no place and no diff stat; the status word only when it is not Running (the embers already say it) | the bar and the tokens; Context, 5h and Week move into the bar's tooltip |

The place (project, branch, worktree) truncates first and can shrink to nothing; the title keeps `width::NAME`; the header's buttons never shrink.

Height: under `layout::SHORT_WINDOW` 760 the pinned task checklist opens folded to its header, so the feed keeps room; once the person opens or folds it, their choice holds.

## Radius

`radius::MD` 6 for rows, buttons, fields, chips and tabs; `radius::LG` 8 for cards, code blocks and panels; `radius::XL` 12 for the composer and every dialog. The kit's own `radius_lg` is 8 (`theme.rs`), because its segmented tabs use it too and 12 would turn them into pills; dialogs and the palette therefore set `.rounded(radius::XL)` themselves. An inner radius is the outer one minus the gap.

## Depth and light

The window is flat: canvas, chrome and surface, separated by hairlines. No shadows.

- `glow(theme.ring)`: what waits for you (a Needs you card, a permission or question card that is not answered, the focused composer) and the one primary button inside such a decision (`lit_primary`), plus New session on Home and Send.
- `halo`: only the mark of a working agent.
- One ring opacity, `RING_ALPHA` 0.55, through `fill::ring`.

## Motion

`motion::FAST` 120 ms for hover fills on navigation rows and cards (through `motion::hover_fill`, so one list never mixes two speeds). Dense rows in the feed and the side panel (feed steps, question options, diff lines, terminal tabs) change fill at once, as the kit's buttons do, and always with `fill::hover`. `BASE` 180 ms for rows that arrive and groups that open, one shared 40 ms clock (`STEP`) for everything that repeats, `EMBERS` and `SHIMMER` 2.4 s, `VERB` 3.2 s. Reduce motion leaves only state changes.

## Icons

- Lucide from the kit, outline: `row_icon` 16 in rows, `inline_icon` 14 inside text; quiet by default, full contrast on hover or selection.
- Each kind of action has its own glyph (`marks::tool_icon`).
- The agent is the embers mark: `widgets::agent_mark` in lists and headers, `embers::resting_icon()` where only an `Icon` fits (the palette). A Shell session shows `SHELL_ICON`. Never `Sparkle` or `Sparkles`.
- A project shows its stack as the brand's own colour logo, the one exception to "one outline icon set": `brands::stack_mark` 16 px without a tile in the sidebar, `brands::stack_tile` on a `TILE_SM` 24 px tile on Home and a `TILE` 40 px tile with a `LOGO` 28 px logo in the project header, `brands::command_icon` as a single-colour silhouette in the palette (a `CommandItem` takes only a mono `Icon`). Marks shaped like an app icon (Swift, Xcode, the Go plate) fill the tile themselves, so there is never a tile inside a tile. Every file is trimmed to its mark, so a logo fills the slot by its larger side; wide wordmarks stay short. The files come from devicon (MIT) and simple-icons (CC0) (`assets/brands/NOTICE.md`); logos that vanish on the dark canvas are recoloured there. A composite stack shows its client first, then the web framework, the server framework, the language; two parts of one kind keep the order of the stack. A project without a stack keeps the outline folder.

## Components

| Need | Use |
| - | - |
| A page | `page::column()` + `page::title(text, Some(page::subtitle(..)))` |
| A section on a page | `widgets::section_label` + its rows, `S2` apart |
| A card | `.card(cx)` from `surface::Card`: `CARD` padding, `LG`, hairline, canvas. A card that waits for the person is `.waiting_card(waiting, cx)`: the waiting ring and the glow while it waits, a plain card after. A toast sets `.bg(theme.popover)` after it |
| What an agent asks | `session/cards`: title row (`title_row`, the mark centred on the first line), the path, one warning line per note, the whole request (a command, a diff or a plan) in a box no taller than `size::ASKED` / `size::PLAN` or 0.36 of the window, "N lines · scroll to read to the end" when it scrolls, one optional field whose words go back with a denial, then the buttons at the right edge, secondary first and the primary last. A cut request says how many characters are not shown and offers Show in terminal. Control and bidirectional characters are spelled out (`ade_core::revealed`), never drawn |
| A list row | `surface::list_row(id, selected, window, cx)`: `ROW` 32, `S3` sides, `S2` gap, `MD`, the selected fill or the hover fill fading over `motion::FAST`. `row_frame()` is the same shape without state, for samples |
| An action | kit `Button`, always with a variant: `primary` only for the commit that Enter runs, `outline` for a clear boundary (empty states, secondary decisions), `ghost` for toolbars, `danger` for destruction. The kit's default (no variant) is not used |
| An action without a label | `Button::new(id).ghost().icon(..).tooltip(..)` |
| Secondary commands | a `dropdown_menu` behind a visible trigger; a destructive item gets `.danger()` and an ellipsis if it asks first |
| A status | `status_chip`, `gate_chip`; a bare dot only with a tooltip that says the word. A working session shows one signal, its breathing embers, so its chip is the word Running without a dot |
| A diff | `code::code_block` with `detail::diff_lines` in the feed, the Changes rows in the panel: the same look in both, the old and the new line number in columns as wide as the longest number of the file (`code::gutter`: `size::DIGIT` 8 per digit, at least two, plus `S3`), the 2 px stripe and 10 % tint, and long lines wrap. A column with no number in the whole file (the old one of a new file, the new one of a deleted file) is left out in the unified view, so the code gets the room |
| Added and removed lines | `diff_stat`, coloured in headers, quiet in lists |
| Code | `code::code_block`: surface, hairline, `LG` |
| A notification | `toasts::push(Toast::info / warning / error(..))`: a column at the right edge with `S2` between cards, newest first, three at most. In a session it starts `S2` under the session header; on other pages it sits in the bottom corner, newest nearest the corner. On Home a session note is not toasted, because Home already shows that session as a card. Card: `CARD` padding, `LG`, popover surface, hairline; the tone's icon, the title in body 500, the message in meta (quiet when there is a title), a close button. Info leaves by itself after 6 s; a warning or an error stays until closed. A failure that would otherwise only reach the log (hooks not installed or removed, history not read, a touch lost on the way to the device) is an error toast that says what to do, with a key so it never piles up; the same touch failure is said once. A toast about a session goes when that session is opened, no longer waits or leaves Usta, and an open session gets none (`toasts::of_session` is its key). OS notices still go through the kit with `NotificationDelivery::System` |
| A disabled button | `.idle(cx, disabled)` from `widgets::Idle`: text in `fill::idle`, the outline in `theme.border`; filled variants use `.idle_solid(cx, ..)`, which adds the hover surface in place of the turquoise or red tint. Never `.disabled(..)` alone |
| The queue | while the agent works, Enter puts the message in a queue right above the status line and ⌘Enter (Ctrl+Enter off the Mac) sends it at once. A caption "Queued, sent when Claude Code finishes", then a meta row per message: the Clock icon, the text on one line, a ghost X to take it out (`queue::queue_row`, `queue::queue_list`). The first one goes when the session stops working and the composer could send, the next only after the agent has worked again or 3 s have passed; the goal card notices a queued `/goal` or `/clear` as it goes |
| Earlier prompts | ↑ in an empty composer brings back the previous prompt of the session, more ↑ goes further back, ↓ comes forward and ends on an empty box. Editing the text or moving the cursor gives the arrows back to the text; the command list keeps them while it is open |
| Jump to the latest | while the feed is scrolled away from its end, one small round outline button (ArrowDown, popover surface) floats centred at the bottom of the feed; it scrolls to the end and follows again. Hidden while following |
| The git note | what a git action said, above the file list, in meta with a close button. After a discard or a hunk revert it also has an outline Undo, which puts the text and its staging back; if the file changed since, nothing is touched and a toast says where the old text is kept |
| Status and usage | one line right above the composer (see Adapting to the window for what a narrow composer leaves out): the thinking line (the embers, the verb, the clock, the activity) on the left, truncating, and the usage on the right: Compact from 70 %, then Context as a `width::CONTEXT_BAR` 64 px bar on a `size::TRACK` 4 px groove (quiet text 30 % over the canvas) filled in the accent, amber from 70 %, with "14k / 200k" tokens beside it and the percentage in its tooltip, then 5h and Week |
| Composer controls | `+` (Mention files, the commands with their `/text` in mono, then Clear the conversation… in red behind a confirmation), the permission mode, the model, the effort chip, then Goal (outline, accent border), Stop while the agent works (outline, Square icon; Escape in the composer does the same when nothing else takes it, ⌘⇧. from anywhere; one ESC to the terminal, never twice within a second and never over an open card) and Send. When the composer is narrower than `width::COMPOSER_ROOMY` 600 the Goal label goes; under `COMPOSER_TIGHT` 460 the model and effort keep only their icons and every caret goes. The permission mode keeps its label at every width, since Auto lets the agent act on its own; `+` and Send never hide. Keys, as in Claude Code desktop: ⌘⇧M switches to the next permission mode the session offers, ⌘⇧I to the next model (`/model`), ⌘⇧E opens the effort slider; they do nothing while the composer's buttons are disabled |
| The effort chip and slider | the chip shows five notches (`size::NOTCH` 3 wide, 4 to 12 tall) filled up to the level, then the level's name. It opens a `width::POPOVER` 288 popover above it: caption Effort with the model, the level in `type_title` 600 in foreground (it fades only while it passes between stops), its hint in meta, or, after the arrows, a `warning` dot and "Not applied yet", a `size::TRACK` 4 track (quiet text 30 % over the popover) filled in the accent, five stops, a `size::THUMB` 16 thumb in `foreground` with a 2 px popover ring, Low and Max under the ends, the keys in caption. The level glides over `motion::BASE` (`transition`), and the label fades as it passes between stops; Reduce motion jumps. A click or a released drag applies at once (`/effort <level>`); ← → Home End preview and the hint says "Not applied yet"; Enter applies; closing without Enter keeps the applied level. A level Usta has not seen opens with no stop chosen: "Not known" as the title, "Choose a level to apply it", no thumb, nothing lit, and Enter sends nothing; the arrows start from Medium. A model without `xhigh` (Opus 4.6, Sonnet 4.6) gets four stops and four notches (`slash::Scale`) |
| The command list | typing a bare `/word` opens it right above the composer, as wide as the composer: popover surface, hairline, `XL`, `S1` padding; rows `ROW_LG` 36 with the icon, the name in body 500 and the `/text` in mono meta; the chosen row in `fill::selected`; Clear sits last behind a hairline in red; a caption with the keys at the bottom. It matches the command's start first, then the start of a word in its name. ↑ ↓ choose, Tab runs the chosen row; Enter runs it only when the text starts a command name or a row was chosen with the arrows, otherwise Enter sends the text as written (`/context` never becomes `/compact`); Escape closes and keeps the text; Goal enters goal mode, Effort opens the slider, Clear asks first |
| Goal mode | the composer's whole border in `theme.primary` with the glow, even without focus; a strip on top with the Target icon, "Goal" in the accent, a quiet one-line explanation and Cancel; the placeholder "Describe what done means…"; Send becomes "Start goal" (primary with the Target icon), disabled until something is written and over 4,000 characters. Escape, Cancel or Goal again leave it. A goal being written stays with its chat as a goal |
| Task steps | `steps::rail` and `steps::meter`. The meter is a `width::METER` 64 track (`TRACK` tall, the track mix of the canvas) filled with the accent up to the done share, then "done / total" in meta; the share glides over `motion::BASE`. The rail draws each task as a `ROW_SM` row with a node in an `ICON`-wide column: a done task is an accent `DOT`, the current one a `size::NODE` 10 accent ring with the title in foreground 500 and the agent's current activity under it in meta, a pending one a hollow `DOT` with its title in `fill::idle`. The hairline between two nodes is lit once the lower node is reached. Only what the agent reported is drawn: no step owners, retries or priority. On Home the meter and a chevron fold the rail into the card (`Reveal`, click, not hover, so the list does not move under the pointer); in a session it is the Tasks block |
| The goal card | under the task list, a plain `card`: an active goal does not wait for the person, so its border is the hairline and the accent is only on the Target icon and the word "Active"; Target icon, "Goal · Active · 12 min" ("just now" in the first minute), then Status (ghost with the Info icon, sends `/goal`) and Stop (outline, sends `/goal clear`); the condition in body, two lines at most. It shows only what Usta saw: that the goal was sent and how long ago. It goes when Stop, `/clear` (any name), `/reset` or `/new` is sent, when Claude Code reports a `/clear` typed in the terminal (`SessionStart` with `source: "clear"`), or when the agent stops |
| A dialog | `window.open_dialog` / `open_alert_dialog` with `.rounded(radius::XL)`; the title names the decision, the button names the result |
| Nothing to show | one quiet sentence and one `outline` button |
| Who speaks in the feed | an icon, not a word: the agent's resting mark above the first reply of a turn, a quiet `CircleUserRound` above the person's bubble, each with its name in a tooltip (`items::speaker`). A question card leads with the question mark icon, Question in its tooltip. Text stays for actions and states |
| Text in a row | a name, a path, a command, an output line or a label from outside never pushes its row: it gets `min_w_0().truncate()` (or wraps with `min_w_0()` in a card), and what must stay whole beside it is `flex_none`. A name beside other meta also gets a `max_w` (`width::NAME`, a terminal tab `width::FIELD`, a command row's note `width::NOTE`). A button with outside text (the project picker, Set a dev command) may shrink (`flex_shrink_1().min_w_0()`): the kit ellipsizes its label. Quiet diff figures over 999 read 1.2k |
| The git actions of a session | Merge (outline) · Open PR (outline) · Commit (primary), at the right edge, the same in every place |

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

Keys that a terminal program needs (Ctrl+R, F-keys) are left to the terminal.

## Words

Nouns for places (`Home`, `Settings`), verbs for commands (`Commit`, `Open the terminal`), short phrases for states (`Needs you`, `Checks passed`). One wording for one action everywhere. An ellipsis (`…`) on a command that opens a dialog or asks for more. No "Are you sure", no "successfully".

## Open

From the audits of 2026-12-20 (`team/projects/usta/design-system-20261220/`), not done yet:


From design pass 2 (`team/projects/usta/design-pass-2/`, research in `docs/research/agent-ide-review.md`):

- labelled buttons still write at the kit's `text_sm` (12.25 px); `.large()` would give body size at the same height but changes every button;
- the goal card cannot yet say Achieved or Failed: the transcript's `goal_status` record is not documented (see `docs/PROGRESS.md` → Open questions);
- from the acceptance (Aigerim, Polina), not done: the goal-mode hint line may go once the mode is known; body 15/24 instead of 14/22; the model keeps its label down to a narrower composer;
- from the review (Ruslan): a typed command that starts a listed name (`/security`) still runs the listed one on Enter, as Claude Code's own completion does;
