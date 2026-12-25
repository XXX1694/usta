## Changelog

- Usta no longer takes more and more memory the longer your agents work.
- A chat you are not looking at keeps only its latest part in memory. Open it and the rest is there again, from the history on the disk.
- The terminal behind a chat keeps 3000 lines. Your own shells keep 10,000 as before.

## Progress

- 2026-12-25. **Memory that grew with the age of a session** (F-13). Four hours with 20 agents: 619 MB after the first hour, 790 MB after the fourth, 44 MB an hour and no end in sight. Three owners, found with `leaks --traceTree` and `malloc_history` on a run at 15 times the pace:
  - **The window held every event of every chat** (`CockpitState.timelines`). The limit counted rows, 1500 of them, and a row is up to 50 events, a block of a subagent up to 40 rows of its own. Twenty chats of four hours each stood at about 1250 rows and were never cut. A chat is now cut by what it holds: 3000 events for the one in front, 600 for the others (`cockpit/aside.rs`). A chat aside also lets go of the edits and checks from before the cut, up to 2200 with their diffs; opening it reads them again (`Store::what_came_before`). The number of changed files stays true meanwhile, also when they cannot be read. Without a history on the disk, while it cannot be written, or once it is damaged, nothing is cut below the old limit.
  - **What works or waits for you is never cut and is not counted**, so ten subagents at work do not push the chat out. The last request always stays. Between it and the end of the chat a part may be missing; the timeline remembers where its end begins (`Rows::begins`), and scrolling up reads what lies between.
  - **The bridge remembered every report of every subagent**, with its text, for as long as the session lived. It keeps the words of the last 64 reports; of the others it keeps the number, the time and the cost, so a cost that comes late still finds its report. It knows at most 320 subagents of a session; one that works is never forgotten.
  - **Terminals.** 10,000 lines of history for each agent, and `Row::grow` of alacritty doubles the room of every row when the width changes. The terminal behind a chat keeps 3000 lines. After a change of the width a thread of its own gives the spare room back, 256 rows at a time, once the width has stood still for 0.4 s (`ade-terminal/src/tidy.rs`). Doing it at once cost 2 to 40 ms for each step of a window being dragged.
- A test that counts what is held keeps `Weak` handles of the events it gave (`pages_aside`, `timeline_kept`), or counts blocks by their size in an allocator of its own (`ade-terminal/tests/all/weight.rs`). None of them measures time.

## Known issues

- When the history on the disk is found broken and a new one is begun, it starts from what the window holds. For a chat aside that is what it held when the damage was found: its last 450 to 600 events, not up to 1500 rows.
- The name Usta offers for a commit comes from the messages since the last commit. In a chat that was aside for long, messages before the cut are not looked at.
- A cost that comes without the words of the report, for one of more than 64 reports ago, is counted in the statistics and not shown on the report.
- A subagent that is written to after more than 256 others have come and gone gets a block of its own instead of its old one.
- A width that changes while a full-screen program runs (vim) is tidied after the program ends.
