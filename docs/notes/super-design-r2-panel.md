## Changelog

- The commit message field no longer sticks to the foot of Changes while the agent works.
- Beside the editor the status bar names the branch, the edits and the context of the session whose files are open, whatever the side panel shows.
- "Give up the merge" reads "Abort the merge", and from a file outside the merge the button reads "Go to the conflict".
- The name of a reviewer is never cut: the file of a comment goes to a second line.
- The tabs of the side panel keep their own gap before the button that opens the panel in a window.
- The line about a conflict starts where the file name starts.
- Several words read better: the second reason in the editor, search in progress, "Click" in Russian, the name field of a pull request, what is to push and to pull.

## Design

- The side panel: the air of the tabs is what the row leaves, between 4 and 10 on each side of a word, and the last tab keeps the gap of the tabs before the button after the row.
- The foot of Changes keeps 20 under whatever stands last, but for a single line of text, which is centred in its own row.
- A name a person needs to read is not cut before a path beside it: the path wraps or is cut from its start.
