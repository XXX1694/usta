## Progress

- 2026-12-25. **What Usta gives to an agent has one way** (`ade-core/src/given.rs`): the log of a check, of a service or of a server, and words of other people. `given::log` takes colours, marks nobody sees, keys and the values of private files out, folds repeated lines ("×12") and keeps the end within 300 lines and 24 KB. `given::letter` does the same for a comment or an issue and also takes HTML comments out, and says that hidden text was there. `given::write` puts it into `given/<session>/` in the data of Usta, readable by the person alone, under a line that says that it is data and no instruction. Paths stay: the agent needs them.
- What an agent reads from such a file is told without its contents, by `Read` and by `cat` alike, so a log does not come back into the history (INT-04).
- The files go after seven days (`given::forget_the_old`) or with their session (`given::forget`).
