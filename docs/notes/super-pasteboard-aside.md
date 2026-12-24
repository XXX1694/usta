## Changelog

- A picture you paste or drop from another app no longer holds the window when that app hangs. After two seconds Usta says "The other app didn't answer".

## Progress

- 2026-12-25. **A picture from the pasteboard is read by a process beside Usta** (`ade-ui/src/carried/aside.rs`, `board.rs`; the door is `--read-pasteboard <name> <count> <folder>`). The app that copied a picture may hand it over only when asked, and reading waits for it: with one that hangs `dataForType:` came back after 60 s, on the main thread.
  - **Why a process and not a thread.** `NSPasteboard` is one object per name in a process and not safe off the main thread: six runs of six ended in a crash when a thread read while the main thread wrote. The older C interface survived the same runs, but its header says "Not thread safe", and a crash of Usta would end every agent.
  - **What the main thread still does:** it asks which kinds lie there and how often the pasteboard was written (thousandths of a second, also with an app that hangs). The reader gets the name and that count, and reads nothing when something else was copied since.
  - **Limits:** the reader says when it begins; from then on it has 2 s. Up to 10 s more are for its start, macOS starts programs slowly under load. The window waits for neither.
  - **Privacy of the pasteboard** (macOS 15.4 and later): when the person chose "Ask" or "Deny" for Usta, ⌘V reads on the main thread as before, because a paste by hand is always allowed there and one from a helper may not be.
- **What stays, for Known issues:** text and files of ⌘V are still read on the main thread, by GPUI. A file an app promises when it is dropped (`NSFilePromiseReceiver`) is still asked for on the main thread: an app that hangs in that very moment holds the window. It was not moved, because without a real drag we could not see whether other apps still hand their files over.

## Design

- The tile of a picture that did not come has a third pair of words: "The other app didn't answer", "Save it, then drop the file".
