## Progress

- 2026-12-25. Nobody's work is lost by the tree or by a save (review of the tree, C-04, C-05). Taking back a new file asks when something is written in it, and the Trash is always told. A draft goes with its file and its folder (`Drafts::go_along`), and no file may take the name of an unsaved text. A save writes or refuses, it never joins by itself: what changed on the disk is met on the screen, told, and only then written (`Disk::write`, `Document::tells_whether_it_was_saved`).
- In a file above 256 KB what came is met again once the hand rests, instead of being joined in the main thread; a file above 2 MB can no longer be written into itself.
- Unsaved texts of closed tabs come back as tabs after a restart; closing such a tab says that its text is kept.

## Design

- The line at the foot of the tree also says where a carried file is now: «README.md is in lib now · Take back».
- ⌘⌫ clears the filter while there is one.
- 2026-12-26. The tree used to stand one file behind: the page told what is in front while it was being drawn, and GPUI calls nobody then. It is told after the drawing now.
