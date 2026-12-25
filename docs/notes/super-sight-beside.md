## Changelog

- Two sessions stand side by side. ⌘\\ opens the last one beside the one you read, so does "Open beside" in its menu, a click with ⌥, or dragging its row onto the right half. ⌘⌥← and ⌘⌥→ go from column to column, ⌘⇧\\ closes one; the agent goes on.

## Progress

- `cockpit/pair.rs`: `selected` is still the active session, so everything that asked for the open one asks for the active one. `Pair` holds the other, which half is active, the share of the left column and what `layout.json` remembers (`beside`).
- `session/pair.rs`: the front `SessionView` never changes: it holds the message box, the drafts, the queue and the files. The second view only shows. When a column becomes active the two trade their feeds, so the scroll stays and nothing typed can reach the quiet one.
- A cover lies over the quiet column: the first click only makes it active, the wheel still scrolls it. Focus that comes there with Tab makes it active too.
- `cockpit/frame.rs`: what gives way first follows from what was asked for last (`Lead`). Two sessions take 440 each.

## Design

- The active column has a line of the text's ink under its head and a bright title; the quiet one a hairline, muted words and one line in place of the message box. No turquoise and no amber for it.
