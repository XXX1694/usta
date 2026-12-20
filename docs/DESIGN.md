# Usta design system

The look and the rules in `docs/VISION.md` → Visual design, turned into code you can call. Start a new screen here: pick a role, then a component, then a token. A view never invents a colour, a size or a gap.

See every token and component in one window:

```
cargo run -p ade-ui -- --gallery
```

The gallery opens without a store, a bridge or settings, so it is safe to run next to a real Usta.

## Where it lives

| File | What it owns |
| - | - |
| `crates/ade-ui/src/theme.rs` | The palette, written once, and window geometry (`layout`) |
| `crates/ade-ui/src/tokens.rs` | Spacing, sizes, radii, type scale, motion, glow and halo |
| `crates/ade-ui/src/fill.rs` | Colour roles that the kit has no name for: hover, selected, waiting ring |
| `crates/ade-ui/src/page.rs` | The page column and the page title |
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
| Hairline | `theme.border` | `#232327` | every 1 px line |
| Control line | `theme.input` | `#2a2a2f` | fields and outline buttons |
| Text | `theme.foreground` | `#ececee` | body text |
| Quiet text | `theme.muted_foreground` | `#8c8c95` | meta, hints, labels (5.7:1 on the canvas) |
| Accent | `theme.primary`, `theme.ring` | `#2fd3c1` | focus, the commit that Enter runs, the working agent, glow |
| Waiting ring | `fill::ring(cx)` | accent at 55 % | the border of what waits for you and of the focused composer |
| Status | `theme.success`, `theme.warning`, `theme.danger` | `#6fcf73`, `#e2a646`, `#e5636b` | dots, short words, diffs |

Selected is always stronger than hovered. A selected row shows it with its own fill and brighter text, never with a leading bar. Status is never colour alone: a dot comes with a word, or with a tooltip that says it.

## Type

`Type` in `tokens.rs`: `type_heading` 20/28 (page titles, weight 600), `type_title` 15/22, `type_body` 13/20 (text, card and row titles at 500), `type_meta` 12/16 (meta, chips, hints), `type_caption` 11/16 (section labels at 500), `type_code` 12/18 with the mono font (code, paths, branches, figures). Sentence case. No final period on labels, buttons and titles.

## Spacing and size

`space::S0_5` … `space::S12` = 2, 4, 8, 12, 16, 20, 24, 32, 40, 48. Parts of one control sit closer than related controls, groups closer than sections:

- inside a control or a row: `S1`–`S2`;
- row padding: `S2` horizontally;
- card padding: `S3`, `S4` for Home cards;
- between sections of a page: `S6`; between groups on Home: `S8`;
- page: `page::column()` gives the width (`INBOX_WIDTH`), `S8` margins and `S6` between blocks.

Heights come from `size`, never from `space`: `ROW_SM` 24, `ROW` 28, `ROW_LG` 32, `ROW_XL` 36, `SUBBAR` 40, `BAR` 44.

Controls use the kit's medium size, the default: do not call `.small()` on a `Button` or an `Input`. The theme's base font is 13 px, which is also the window's `rem`, so the kit's sizes come out at 13/16 of their nominal value: medium is 26 px, small only 19.5 px with an 11 px icon. The only exceptions are the sidebar search field, which sits on the nav column, and the close button inside a terminal tab, which lives in a 24 px chip and stays extra small.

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
| An action | kit `Button`, always with a variant: `primary` only for the commit that Enter runs, `outline` for a clear boundary (empty states, secondary decisions), `ghost` for toolbars, `danger` for destruction. The kit's default (no variant) is not used |
| An action without a label | `Button::new(id).ghost().icon(..).tooltip(..)` |
| Secondary commands | a `dropdown_menu` behind a visible trigger; a destructive item gets `.danger()` and an ellipsis if it asks first |
| A status | `status_chip`, `gate_chip`; a bare dot only with a tooltip that says the word |
| Added and removed lines | `diff_stat`, coloured in headers, quiet in lists |
| Code | `code::code_block`: surface, hairline, `LG` |
| A notification | the kit's `Notification`, top right, 86 px from the top (`theme.rs`): on a session it sits under the header and over the top of the side panel |
| A dialog | `window.open_dialog` / `open_alert_dialog` with `.rounded(radius::XL)`; the title names the decision, the button names the result |
| Nothing to show | one quiet sentence and one `outline` button |
| The git actions of a session | Merge (outline) · Open PR (outline) · Commit (primary), at the right edge, the same in every place |

## Words

Nouns for places (`Home`, `Settings`), verbs for commands (`Commit`, `Open the terminal`), short phrases for states (`Needs you`, `Checks passed`). One wording for one action everywhere. An ellipsis (`…`) on a command that opens a dialog or asks for more. No "Are you sure", no "successfully".

## Open

From the audits of 2026-12-20 (`team/projects/usta/design-system-20261220/`), not done yet:

- one diff view: the Changes panel still draws git diffs with line numbers and no wrap, and timeline diffs wrapped without numbers;
- `Card` and `ListRow` as components instead of repeated `h_flex` chains;
- disabled buttons read too faintly, and a disabled primary keeps a turquoise tint;
- the selected segmented tab is close to its track (`#26262b` on `#18181b`);
- the dialog scrim leaves the sidebar bright;
- a working session shows both breathing embers and a white Running dot;
- Add project and Settings use quiet text, Home and New session full text;
- a toast shows its second line in full text with no close button and no action (the kit's `Notification`);
- toasts stack on top of each other instead of in a column, and on Home the top-right toast covers New session;
- card paddings differ between Home rows, question cards and task cards;
- sidebar titles truncate at different widths depending on the meta beside them;
- tight fits: a 26 px button in a 28 px group header, the terminal "+" (26) next to 24 px chips, a small segmented tab bar next to medium buttons in a subbar;
- `border_1` and `border(HAIRLINE)` both appear for the same 1 px line;
- the brands test keeps its own copy of the detector's labels, because `ade-project` keeps them private; a new label shows the folder until someone adds it.
