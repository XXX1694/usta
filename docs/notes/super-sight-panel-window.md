## Changelog

- The panel can stand in a window of its own: the button at the end of its tabs or the palette. It follows the session that is open; ⌘J brings the window forward, ⌘W puts the panel back.

## Progress

- `shell/apart.rs`: the window has a `Panel` of its own; what was written there (a commit message, a comment) and which files were seen are handed over both ways (`panel/apart.rs`).
- While it is apart `Cockpit::panel_shown` is true and the main window keeps no room for it. Whoever wants to show the panel emits `PanelWanted`.
- A terminal hears its focus in the window it stands in (`TerminalView::stands_in`).
- `layout.json` keeps the place of the window (`panel_window`); it opens again with Usta. If its screen is gone it opens in the middle.
