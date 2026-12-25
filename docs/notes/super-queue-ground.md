## Progress

- 2026-12-25. **Ground for the queue in the host.** Every write into a terminal says why (`ade_terminal::Why`): the person, an answer of the terminal itself, or one of the five words Usta may begin a turn with; these five are noted down with their size, never with their text. Reading the screen of Claude Code (`reading.rs`) moved from the window to `ade-terminal`, so the host sees a menu as well. The bridge can be given the checks of one task (`OwnChecks`) and asked whether a message stands in the transcript (`was_told`). What a tab was started from (`About`) is described in `ade-host`, for both sides.
- Nothing of it is seen in the window.
