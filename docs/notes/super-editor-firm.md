## Changelog

- A file and a link to it open in one tab and have one text.
- "Come back here" knows what you saved in Usta while the agent worked and offers to leave it.
- "Past versions of the file" in the palette brings an earlier text back; it is one step of the undo.
- A replacement in many files that a full disk stopped names the files that are left changed, and the undo can be asked again.
- Fixes and new names from a language server land only where they were counted. A rename that would move files is refused as a whole.
- A language server that stops answering is told of and can be started again; "Restart the language server" is in the palette.
- Language servers hear of what changes on the disk, leave a copy before it is removed and end with Usta.
- In the changes the down arrow leads from the message to the lines, and Cmd+Option+Z takes the change under the cursor back.
- A project is checked by its language server only while no agent works in it: the check waits for the end of the turn and covers what the agent wrote.

## Progress

- 2026-12-26. Both reviews of the editor are answered in one branch. Notes of what a person saved stand beside the points in the git folder as `by-hand`, one line a file, and are thrown away with the points.
- `RootWatch` of `ade-files` is the only watch over a whole folder; everything else follows single files.
- A release is built with the feature `code`; `image.sh` refuses an image without the grammars.
- `licences.rs` in `ade-files` names the terms a crate may have. A new one is added there by hand, with a reason.
- A language server hears whether its edits landed only after the window decided. `checkOnSave` of rust-analyzer is off, Usta asks for `runFlycheck` itself.
- `rest <ms>` in a driven script waits by the real clock, for servers and agents that are real.
