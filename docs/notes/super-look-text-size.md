## Design system

- The size of the text is chosen: 90, 100, 110, 120, 130 %, with ⌘+, ⌘− and ⌘0, in the menu View, in the palette and in Settings, Look. `prefs::Prefs::text_size` keeps it, `text_size::follow` puts it on: it sets the scale of `tokens::scale`, dresses the kit again with its own `font_size` times the scale and redraws. The terminal keeps a size of its own.
- What grows: letters, lines, rows, icons, the widths that hold words. What does not: spacing, radii, hairlines, the head of the window, devices, drawings, the columns the person has set.
- A list that remembers the heights of its rows forgets them with `text_size::keeps_its_rows_whole(&list, cx)`. A dialog is as wide as `text_size::within(width, window)` allows.
- `USTA_TEXT=130` sets the size in a driven debug build.
- The panel is never narrower than its words (`layout::panel_range`): 320 at 100 %, 369 at 130 %. The width the person chose comes back with the smaller text (`Cockpit::wished_panel`).
- What is asked in Team is shown whole, up to eight lines, and ends with `…` when it is longer (`team/whole.rs`).
- The answers of a request stand in one order: Allow, Deny, Always allow, Reply. Deny never moves. While the field of Reply is open, Always allow is off: Shift-Tab from the field leads to Deny, as before.
