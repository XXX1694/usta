## Progress

- 2026-12-25. **A terminal as one string (host, step 3 of N-01).** `Emulator::replay()` writes down everything a terminal shows and knows: history, screen, the primary screen under the alternate one, colours, links, wrapped lines, modes, scroll region, tab stops, charsets, both cursors. Fed to a new `Emulator` of the same size it brings back the same terminal, and it goes on the same way. It is plain ANSI, so an older or newer window can read it.
- What the library does not tell (`replay/probes.rs`: the scroll region, the tab stops, the active charset) is found by moving a cursor over a blank page and putting the real page back.
- A replay may be taken in the middle of a sequence or of a letter: `boundary.rs` keeps the bytes that have begun, they stand at the end of the string. A synchronized frame that has begun is shown as far as it came.
- Held by a test that writes 400 random programs into a terminal, compares it with its replay, lets both go on and compares again. What it does not carry over: the cursor saved in the alternate screen during an earlier visit, the stack of titles, a cursor saved apart when the real one stands outside its region in origin mode, and a wrap mark on a line whose last cell the cursor is waiting at.
- An unfinished string longer than 1 MiB is not kept, only that one has begun. Left out by name, held by a test over every mode: the vi mode and the keyboard of kitty, which is off in Usta.
- The size must be the same. The title is not in the string, the host sends it beside it.
