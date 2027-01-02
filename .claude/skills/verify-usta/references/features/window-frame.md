# Window, columns and menu bar

One window of glass: a strip of capsules on top and two islands under it, a middle and a side panel, 8 from the edge of the window and 8 apart, 4 apart under 1000 wide. The panel folds when the room is short, and everything stands where it stood after a restart.

## Sub-features

- `frame-strip`: the strip is 52 high, begins after the traffic lights and moves the window. In capsules from the left: Home (the eagle) and `Projects`; the pills of the sessions and `+` for a new one; then, at the right, `N need you` with its keys, the limits, the search and the door of the panel. Under 1184 wide `N need you` loses its words, under 1000 the limits leave for the status bar; the pills are named as room comes. No word stands on the bare glass.
- `frame-columns`: shows and hides the panel, and folds it in a narrow window; beside two chats it gives way first.
- `frame-memory`: keeps place, widths, pins and folds.
- `frame-quiet-panel`: folds an empty panel until the first change comes.
- `frame-panel-window`: puts the panel into a window of its own and takes it back.
- `frame-panel-stays`: holds that panel at one session while the person goes on elsewhere.
- `frame-menu-bar`: Usta, Edit, View, Session, Window and Help in the menu bar of macOS.
- `frame-one-usta`: one Usta for one data folder; a second one says so and closes.

## How to get to it (user POV)

- `cmd-j` for the panel, or its doors `id:strip-panel` and `id:session-panel-toggle`. On Home the same key and door turn the overview.
- `cmd-b` or `id:strip-projects` for the list of projects.
- The button at the end of the tabs of the panel, or `Open the panel in a window` in the palette. The button always stands there. Tabs that have no room, as in Kazakh at 880 wide, go into `…` before it (`id:panel-tabs-more`), and the chosen tab is never one of them.
- Drag the edge of a column, a double click puts it back.

## Driving it with the driver

One picture: `scripts/play.sh feature window-frame`.

Preconditions:

- Scene `chat` at 1440x900.

Steps:

- **Fold.** `key cmd-j`. The middle takes the room and the text does not jump. The islands of the chat reach from the left edge to the panel at every moment of the way.
- **Narrow.** `resize 880 678`. Chat and panel still stand side by side, 4 apart; the pills are signs and the limits have left the strip.
- **Films of the islands.** `PLAY='scripts/shots/film-island-*.txt' scripts/shots.sh target/debug/ade-ui <folder>` on a Mac: the pill that travels, the card between the lanes, the panel, the second chat and the plate under a tab. On GitHub a branch `shots/**` with `export PLAY='scripts/shots/film-island-*.txt'` in `scripts/shots/plan.sh` gives them as the artifact `shots`.
- **Own window.** `click id:panel-apart`. The panel leaves the window and the middle takes its room.
- **Tabs of the panel.** `click label:Team`, then `click label:Changes`. The plate glides to the word and the body comes from the side that word stands on; `key cmd-shift-g` brings Changes with no motion.

## Gotchas

- A column keeps the width a person gave it and gives its island the gaps: a panel of 480 shows an island of 468.
- The panel in a window of its own and the window that refuses a second Usta are not glass yet.
- The strip moves the window wherever no capsule lies; the islands begin right under it.
- The least window is 880 by 678: the strip took 44 from the height of the islands; island heads are 46, six shorter than the strip, so six of those forty-four came back.
- Board, Variants and Code keep a head of their own inside the island (46 high); Settings and the page of a project keep theirs over the text as it scrolls.
- A tab chosen while another still comes goes on from where that one was, it does not go dark again. Under Reduce motion and from the keyboard the body is simply there.
- A script speaks to the first window only. What the panel does in its own window is seen by the tests `panel_window.rs`.
