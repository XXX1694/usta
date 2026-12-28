# super/glass

The first step of the look «Острова»: the window is glass and the three columns of today's layout are three flat islands on it. Nothing else of the layout changed. The owner chose the look on 2026-12-28 and corrected it the same morning: flat, no bright edge, no bulge, no glow, depth from transparency alone.

## Changelog

- The window is glass. macOS blurs the desktop behind it and Usta lays a thin wash over that; the sidebar, the middle and the side panel lie on it as three flat sheets of denser glass, 8 from the edge of the window and 8 apart (4 apart in a window under 1000 wide). The sidebar is the lightest of them, the chat and the panel are the densest. No shadow, no bright edge, no gradient: a sheet is one fill and one hairline.
- `Settings` > `Look` > `Glass` has three stops: `Clear`, `Tinted` (as it comes) and `Off`. With Reduce transparency of macOS, in full screen and with `Off` the window is opaque and the islands are solid steps over a plain field. With Increase contrast of macOS the islands are nearly solid and their hairline is strong.
- Text keeps reading over any desktop: where a pale ink would fall under 4.5 to 1 on glass over a white or a black desktop, it is moved just as far as it has to.
- Two chats side by side in the narrowest window share the middle evenly, 432 each. Before, one took 440 and the other the rest.
- The status bar and the strip of the demo are strips of the lightest glass at the foot of the window.
- The traffic lights of macOS stand 8 lower and 8 further right, in the head of the first island.

## Progress

### How it is built

- **The wash is laid by a third route, neither A nor B of the spec.** The root of a window (`gpui_kit::base::Root`) is `Styled`, and its own style is refined over what the kit's plugin sets (`gpui-base-1.0.0/src/root.rs`: `content.refine_style(&self.style)` after the plugins). So `desk::keep` makes the root transparent once, and the shell paints the wash or the field itself. The theme of the kit is untouched: `theme.background` stays the opaque page, so every kit component that paints it (`Dialog`, `Sheet`, `Kbd`, `Separator`, tabs, the toggle) stays opaque, and so do the 58 knock-outs. Route A would have made the dialog of the palette translucent (`dialog.rs:839` paints `tokens.background`), route B would have moved 58 call sites.
- **`desk.rs` knows what is behind the window**: `Behind::{Nothing, Blurred, Shown(StandIn)}`, the stop of the setting and the two settings of macOS. A test window has nothing behind it and is opaque. A driven run paints a stand-in desk under the wash (`USTA_DESK=white|black|picture`, `picture` by default) and keeps the window opaque, so a picture is the same every time. Only a real run asks macOS for the blur (`WindowBackgroundAppearance::Blurred`), and switches it while it runs (`Window::set_background_appearance`) when the setting, Reduce transparency or full screen changes.
- **Reduce transparency and Increase contrast** are read from `NSWorkspace` through `objc2-app-kit` (feature `NSAccessibility`): two safe calls, no `unsafe`. They are read when Usta starts and each time its window comes to the front again, not by a notification: a person changes them in System Settings, which is another window. A change made while Usta stays in front is seen at the next activation.
- **The glass of a look** is the table `[glass]`: `window`, `clear`, `field`, `chrome`, `card`, `pane`, `overlay`, `hair`, `shadow`. `black.toml` and `light.toml` write theirs; the other four looks and a theme of one's own get theirs by one rule from their ground (`look/material.rs`), and a theme may write any of the nine itself.
- **One helper draws an island**: `surface::island(Material)` (fill, hairline, radius 14; a shadow under `Material::Overlay` alone) and `surface::rimmed`, the same for a column, where the hairline lies over the content and takes no room.
- **A column keeps its width and gives its island the gaps.** `fit()` and the widths a person chose are untouched, so `tests/all/frame.rs` holds as it was. The island of a column at the side of the window is 12 narrower than the column (8 to the edge, 4 to the gap), 10 under 1000. Restated for that: `fold.rs` (panel 468 of 480; chat and panel at least 430 at 880, before 439 and 430), `look.rs` (heads at 8, not 0), `first_run.rs`, `commits_floor.rs`, `changes_files.rs`, `two_sessions.rs`, `two_sessions_hands.rs`, `team_view/stage.rs`. `kit.rs` scrolls to its Save button: the page is 16 shorter and the button stood half under its end.
- **The islands follow the motion of PR 60.** While a column opens its island grows with it and the island of the middle gives way, the gap between them growing from 0 to 8. While a column closes, its strip is still the opaque page over the middle, as before: islands in motion are their own step.

### Where the spec was wrong or was not followed

- Routes A and B: see above, a third one was there.
- `glass.pane` is 96 % in the dark look and 97 % in the light one, not 94 and 95, and its colour is the page (`#050505`, `#fcfcfc`), not `#0a0a0b` and white. Reason: the knock-outs. 58 places paint the opaque page over a pane (the foot of the chat, sticky heads, the strips of Preview). Over a white desktop a pane of 94 % stands 11 levels above them and every one shows as a darker band; at 96 % it is under 4.
- `glass.hair` is 13 % white and 19 % black, not 9 and 10. The test of the spec (the hairline 1.3 from the field) failed at 9 % over a black desktop in the dark look (1.22) and at 10 % over a white one in the light look (1.16). The rule of the spec was followed: the hairline was raised, no shadow came back.
- The quiet inks got no second set of values "on glass". An ink that does not read on a sheet of glass is moved by the rule that already mends a theme of one's own (`look/pairs.rs`), when the look is worn and only while glass shows through. In the black look that moves `ink.idle` and `line.field` a little; without glass no ink moves (`look/material.rs`, `without_glass_no_ink_moves…`).
- The spec asks to observe `NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification`. It is not observed: the two settings are read anew when the window comes to the front, which needs no block and no `unsafe`. The feature `NSAccessibility` of `objc2-app-kit` was already switched on by the kit's own use of the crate and is now named in `Cargo.toml`.

### Decisions taken alone

- The driven run stands on the `picture` desk when nothing is said, because a person sees glass by default.
- The opaque variant paints a plain field (`#060607`, `#ececef`) and no coloured spots: the owner asked for no glow.
- The status bar and the strip of the demo stay edge to edge, as strips of `glass.chrome` with a hairline above. As a floating island the bar would take 12 more of the height and change what fits into it.
- The panel in a window of its own, the window that refuses a second Usta and the title bar of the gallery are not glass yet.
- `Since` of `look-glass` in the feature map is `0.12.0`.

### Measured

- At rest a glass window asks for no frames: `islands::a_glass_window_at_rest_asks_for_no_frames` (120 ticks, 0 frames), and `perf idle::a_glass_window_asks_for_no_more_frames_than_an_opaque_one` beside the opaque one. Numbers of the run are in the pull request.
- **Not measured: the cost of the blur in the window server**, in frames and in energy. It needs a real window in front of a moving desktop, and an agent opens none. How to measure it by hand is in the pull request.

### Known

- Over a very bright desktop in the dark look (and a very dark one in the light look) a knock-out is up to 4 levels darker than the pane around it. It goes when the views that need a knock-out lay their parts side by side instead.
- A closing column is not an island while it closes (360 ms).
- `ground.scrim`, the plates and the session colours of the spec are not in `[glass]` yet: nothing draws them before slices 2 and 4.

### Words for a reader of Kazakh (Б-12)

`settings`: `glass` «Шыны», `desktop_through_the_window` «Жұмыс үстелі терезе арқылы қаншалықты көрінеді», `glass_clear` «Мөлдір», `glass_tinted` «Күңгірт», `glass_off` «Өшірулі».

## Design

For `docs/DESIGN.md`, "The look in seven rules", rules 1, 2 and 7:

1. **Flat glass, in three weights.** `glass.window` under everything; `glass.chrome`, `glass.card`, `glass.pane` for islands, each one colour with alpha; `glass.overlay`, opaque, for whatever covers an island. A view asks `surface::island(material)` (or `surface::rimmed` for a column) and names no fill, alpha, border or shadow itself. `ground.page` is the paper of a pane and the colour of a knock-out.
2. **Depth by density only.** A fill and a hairline. No upper edge, no gradient, no inset shadow, no drop shadow under an island on the field, no blur inside the window. A shadow belongs to `glass.overlay` alone (`tokens::island::over_shadow`), and `roles::only_what_covers_others_casts_a_shadow` holds that no view makes one.
7. **Islands keep 8 apart and 8 from the edge** (`tokens::island`: `EDGE`, `GAP`, `GAP_TIGHT` 4 under 1000 wide), round by 14 (`radius::PANE`). Nothing coloured touches a round corner: a knock-out at the foot of an island is `.at_the_foot()` (`surface::Foot`).

A new section "Glass" after "Colour":

| Token | black | light | Use |
| - | - | - | - |
| `glass.window` | `#0000009e` (62 %) | `#e8e8ed8c` (55 %) | the wash over the desktop, painted once under everything; the field between islands |
| `glass.clear` | `#00000080` (50 %) | `#e8e8ed6b` (42 %) | the wash of the stop `Clear` |
| `glass.field` | `#060607` | `#ececef` | the window without glass |
| `glass.chrome` | `#141416c7` (78 %) | `#ffffffd1` (82 %) | the sidebar, the status bar; later the strip and the command island |
| `glass.card` | `#101012d1` (82 %) | `#ffffffdb` (86 %) | later a session on Home |
| `glass.pane` | `#050505f5` (96 %) | `#fcfcfcf7` (97 %) | what is read for long: chat, diff, terminal, a page |
| `glass.overlay` | `#1c1c1f` | `#ffffff` | whatever covers an island; opaque |
| `glass.hair` | `#ffffff21` (13 %) | `#00000030` (19 %) | the 1 px line around an island |
| `glass.shadow` | `#0000006b` | `#00000029` | under `glass.overlay` only |

A look that writes no `[glass]` gets it from its ground: the wash is black (dark) or the page a little darker (light), `chrome` is `ground.card` (dark) or `ground.popover` (light), `card` is `ground.inset` or `ground.popover`, `pane` is `ground.page`, `overlay` is `ground.popover`, with the alphas above; the hairline is `ink.text` at 13 % (dark) or black at 22 % (light).

Two variants every look answers:

- **Opaque** (the stop `Off`, Reduce transparency, full screen, a test): the window paints `glass.field`; the islands keep their fills and are solid steps over it.
- **Increased contrast**: the wash is 86 % (dark) or 88 % (light), `chrome` and `card` at least 97 %, `pane` 99 %, the hairline 42 % or 52 %, and every text ink reads at 7 to 1.

The rule of the tests (`look/material.rs`): every ink reads at 4.5 on `chrome`, `card` and `pane` over a white and over a black desktop, through both stops of the wash; the hairline of an island stands 1.3 from the field and from its own fill, with and without glass.

The stand-in desk of a picture: `USTA_DESK=white|black|picture`. A picture never shows the blur of macOS.
