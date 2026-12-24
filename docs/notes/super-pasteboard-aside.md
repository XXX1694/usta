## Changelog

- A picture you paste or drop from another app no longer holds the window when that app hangs. After two seconds Usta says "The other app didn't answer".

## Progress

- 2026-12-25. **A picture from the pasteboard is read by a process beside Usta** (`ade-ui/src/carried/aside.rs`, `board.rs`; the door is `--read-pasteboard <name> <count> <folder>`). The app that copied a picture may hand it over only when asked, and reading waits for it: with one that hangs `dataForType:` came back after 60 s, on the main thread.
  - **Why a process and not a thread.** `NSPasteboard` is one object per name in a process and not safe off the main thread: six runs of six ended in a crash when a thread read while the main thread wrote. The older C interface survived the same runs, but its header says "Not thread safe", and a crash of Usta would end every agent.
  - **What the main thread still does:** it asks which kinds lie there and how often the pasteboard was written (thousandths of a second, also with an app that hangs). The reader gets the name and that count, and reads nothing when something else was copied since.
  - **Limits:** the reader says when it begins; from then on it has 2 s to get the picture and, once it has it, 10 s more to write it down. Up to 10 s are for its start, macOS starts programs slowly under load. The window waits for none of it. A reader nobody waits for any more ends by itself (`alarm`).
  - **The same picture is read once at a time:** a held ⌘V starts one reader, not one per repeat (`Shelf::is_reading`, by the name of the pasteboard and its count).
  - **The file** belongs to the person alone (600, its folder 700). It is written beside its place and moved there whole; a half goes with the reader.
  - **Privacy of the pasteboard** (macOS 15.4 and later): macOS may ask before a program reads the general pasteboard; a paste by hand is always allowed, a reader beside Usta probably does not count as one. When macOS has asked (`accessBehavior` is Ask or Deny), the reader waits 30 s for the person instead of 2. The first question of all comes only while it reads: after 2 s of silence the main thread looks at the state again (`Guard`), and when macOS has begun to ask, the rest of the 30 s is waited too. A refusal says "macOS didn't let Usta read it", "Allow it in System Settings". The reading stays beside Usta. Not seen live: it needs the general pasteboard of the person.

## Known issues

- Text and files of ⌘V are still read on the main thread, by GPUI: an app that hangs holds the window until it answers.
- A file an app promises when it is dropped (`NSFilePromiseReceiver`) is asked for on the main thread. An app that hangs in that very moment holds the window. To move it needs a real drag to be seen first.
- A dropped picture is read after the drag has ended. An app that hands it over only during the drag would no longer be served; Safari, Chrome and Photos are to be tried.

## Design

- The tile of a picture that did not come has two more pairs of words: "The other app didn't answer", "Save it, then drop the file", and "macOS didn't let Usta read it", "Allow it in System Settings".
