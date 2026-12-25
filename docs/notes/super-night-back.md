## Changelog

- Every message can bring the files of the project back to how they were before it. A list shows first what would change, and your own edits are left alone.

## Progress

- 2026-12-25. **Go back to here** (`cockpit/back.rs`, `session/back/`). The points were kept before each message since long, now the window knows them.
  - The hour beside a message turns into the sign of the return under the pointer. Without a point its hint says why: no git, or no longer kept. In the palette "go back" lists the messages of the chat that have a point.
  - A message and its point belong together by their time, 15 s apart at most. Nothing about it is written into the store.
  - The window lists what comes back, goes away and returns, what the person changed, and what stays with the reason, each file with its lines. Under it stands what never comes back, and what the agent did since then that is of this kind: commits, pushes, packages, containers, a database, a server.
  - "Go back, keep mine" leaves the files of the person. "Go back with mine too" keeps their text in the point before the return, and Undo brings it back.
  - The files are compared once more at the press. When they changed meanwhile, the new list stands in the window and nothing goes back. The bridge looks a last time before it writes.
  - After the return a line over the message field says so until the next message, with Undo. Undo leaves alone what was written after the return. Files that did not come back are named with the reason and can be tried again.
  - The feed keeps a row "Went back to 14:41". Pressed, it leads to the files as they were before that return, as long as the point is kept.
  - A message with a point is a stop of the feed: the arrows come to it and show its sign, Tab goes to the sign, Enter opens the window.

## Design

- Window 560 wide, the list in it up to 360 high, six files of a group and "N more". The words of the design, and these of my own: "Files that did not come back: 2" and "The files could not be compared".
- The sign changes places with the hour at once, not within 120 ms.

## Known issues

- The deeds since the message are read from the part of the chat that is in the window.
- What was written before the marks at the end of a turn existed is said to be nobody's: Usta does not know whose edits they are.
