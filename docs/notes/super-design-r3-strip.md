## Changelog

- The tabs of the sessions use the room of the strip: the open one is named whole, then those that wait for you, then the others, and no gap stays beside a tab without a name.
- A session from the history has its tab while it is open.
- Settings are found by the words on their buttons and by the chosen value, not only by their names.
- A long hint is told in several lines and never leaves the window.
- The list of chapters in Settings stays on Shortcuts while you choose a key that is taken.
- The command palette no longer changes its height in the moment it opens.
- The weeks in Only on this Mac have their dates on one line.
- A few Russian and Kazakh lines say what they mean: work with the lid closed, commenting lines, the servers an agent used.

## Progress

- Design polish, third round: the strip, the palette and Settings. The palette still drops the project of a session whose name needs the room, as `docs/DESIGN.md` says.

## Design

- Room in the strip goes by turns: the open pill up to `strip::NAME_WHOLE`, then the pills that wait, then the rest. When every pill can have `strip::NAME_LEAST`, all are named and those that wait are shortened last; else names are given whole one after another, the last one cut, and the rest are signs. What a name leaves at the end of a word goes to the next one.
- The open pill is never a bare sign while a name of `strip::NAME_LEAST` can be had by folding others into `+N`. The open session always has a pill; an ended one stands last and leaves when another is opened.
- Every hint that is not one of a button of the kit is `tip::words` or `tip::shown`: at most `width::TIP` 440 wide and never wider than the window. No view makes a `Tooltip` of plain words itself (`roles::every_hint_is_made_where_it_learns_to_wrap`).
- A row of Settings hands over a `Control`, which carries the words written on it, so the search sees all that the row shows. Only a bare switch has none.
- A chapter that was chosen stays marked until the page itself is scrolled.
- The list of the palette is seen from the frame in which its height is settled.
