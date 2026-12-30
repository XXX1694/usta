# Window, columns and menu bar

One window of glass with three islands on it: a sidebar, a middle and a side panel, 8 from the edge of the window and 8 apart, 4 apart under 1000 wide. Columns fold when the room is short, and everything stands where it stood after a restart.

## Sub-features

- `frame-columns`: shows and hides the sidebar and the panel, and folds one of them in a narrow window.
- `frame-memory`: keeps place, widths, pins and folds.
- `frame-quiet-panel`: folds an empty panel until the first change comes.
- `frame-panel-window`: puts the panel into a window of its own and takes it back.
- `frame-panel-stays`: holds that panel at one session while the person goes on elsewhere.
- `frame-menu-bar`: Usta, Edit, View, Session, Window and Help in the menu bar of macOS.
- `frame-one-usta`: one Usta for one data folder; a second one says so and closes.

## How to get to it (user POV)

- `cmd-b` for the sidebar, `cmd-j` for the panel, or their buttons `id:sidebar-toggle` and `id:session-panel-toggle`.
- The button at the end of the tabs of the panel, or `Open the panel in a window` in the palette.
- Drag the edge of a column, a double click puts it back.

## Driving it with the driver

One picture: `scripts/feature.sh window-frame`.

Preconditions:

- Scene `chat` at 1440x900.

Steps:

- **Fold.** `key cmd-b`, then `key cmd-j`. The middle takes the room and the text does not jump.
- **Narrow.** `resize 880 640`. The sidebar gives way before the chat does, and the gap between the two islands that are left is 4.
- **Own window.** `click id:panel-apart`. The panel leaves the window and the middle takes its room.
- **Tabs of the panel.** `click label:Team`, then `click label:Changes`. The line glides to the word and the body comes from the side that word stands on; `key cmd-shift-g` brings Changes with no motion.

## Gotchas

- A column keeps the width a person gave it and gives its island the gaps: a panel of 480 shows an island of 468.
- The panel in a window of its own and the window that refuses a second Usta are not glass yet.
- The 8 of the field above the islands move the window like a head does.
- A tab chosen while another still comes goes on from where that one was, it does not go dark again. Under Reduce motion and from the keyboard the body is simply there.
- A script speaks to the first window only. What the panel does in its own window is seen by the tests `panel_window.rs`.
