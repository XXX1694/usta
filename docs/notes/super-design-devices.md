## Changelog

- The line under a phone no longer lies on its buttons and shows no stumps of words: what has no room goes to a line of its own or leaves whole.
- `Point` is its icon where the word would cover a tab of Preview.
- A long name of a report of the device board takes two lines instead of being cut.
- The report of a run tells a failure once, under What failed, and keeps the names of its lanes on top while it is scrolled; so does the comparison of variants.
- The words of a report are in the language of the window: the web page, the count of steps, the time of a lane.
- The words of variants about tests, checks, the limit and the folders can be read one way only, and `Take this` of a variant at work says why it rests.
- A compared step in the message box is called by its words, and the line about changed screens has a sign of its own.

## Design

- A pinned line of names stands over a table of columns once its heads have scrolled away: a solid sheet of the pane with a hairline, no fade, the wheel passes through (`pinned.rs`).
- Under a live screen the least needed leaves whole first: the name of the second best source, then the words about who has the screen; the sign stays and says them under the pointer.
