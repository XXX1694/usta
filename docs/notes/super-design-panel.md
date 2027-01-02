## Changelog

- The tabs of the side panel never run past its edge: what has no room goes into `…`, the chosen tab stays, and the button that opens the panel in a window always stands.
- Files says that a folder is not there instead of "No access".
- A terminal whose folder is gone says so in your language, once, with Restart under it.
- The road of Changes keeps its ring on PR until the pull request is merged, and its last stop reads Merge until then.
- Under a pushed branch, "3 more" no longer stands alone without rows.
- A failed pull request offers "Let Claude fix, up to 3 times…" under the log and "Ask Claude to fix" at the foot; resolving a merge is asked with the same words.
- The menu of a pull request leaves out what already has a button on the screen, and the head has one link to GitHub.
- The question about Claude fixing checks has the same button as every other question, two paragraphs and room under its title.
- What a side of a conflict drops is shown from where the two lines differ, one side a line.
- The proposed commit message ends with "…" when it does not fit.
- The editor shows Chat only where the panel does not offer it.
- The line under an editor tab is as wide as its name.
- "and 1 more reason" stands beside the reason, not among the buttons.
- Several words in Russian and Kazakh read better: a file that looks private, outside contributor, waits for review, theirs.

## Design

- The side panel: a row of tabs that does not fit drops its counts, then takes the short names, then puts the tabs at its end into `…`. The chosen tab and the button after the row are never put away.
- A menu of `…` holds only what has no button on the same screen.
- A question in a dialog is confirmed by the solid turquoise block; `Weight::Bright` is for the update alone.
