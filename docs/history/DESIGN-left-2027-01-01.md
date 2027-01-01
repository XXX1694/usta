# Usta, history: the lines that left `docs/DESIGN.md` on 2027-01-01

When the components and the rules of single releases moved to `docs/design/`, these lines did not move with a section: each was replaced in `docs/DESIGN.md` by a pointer. They stand here as they stood, so that no line is lost. Every value of the two tables that a look file writes was held against `crates/ade-ui/src/look/ready/black.toml` and `light.toml` that day and was the same, 39 of 41; `ink.idle` and `ink.at_rest` are mixed in `look/mod.rs`. History: nobody reads this file whole.

## Colour, with the values of the black look

The key is the name of the role in a look file (`crates/ade-ui/src/look/ready/*.toml`); the values are those of the black look. A look is one TOML file, read once into `Look` and worn through one door, `look::wear`, which dresses GPUI Kit from the same roles (`look/kit.rs`).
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

## Glass, with the values of the black and the light look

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

## Pointers into `docs/PROGRESS.md` and to a row of Components

- The figures are in `docs/PROGRESS.md` → Performance.
| A card that asks | ⌘⇧A scrolls to it and puts the keyboard on it, Tab goes to the first answer; "What an agent asks" has the rest |
- the active goal cannot yet say Achieved or Failed: the transcript's `goal_status` record is not documented (see `docs/PROGRESS.md` → Open questions);
