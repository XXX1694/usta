## Changelog
- The three answers of the quit question stand in one line in English, Russian and Kazakh.
- A note on Home stands above the command island and no longer covers it.
- A button of the strip or of the status bar says nothing while what it opens is open, and no hint hangs over a dialog.
- The sessions folded into `+N` show what they do in their own colours, and the button is round like the rest of the strip.
- A session that waits has its amber dot in the command palette too.
- The compared variants end where their table ends, and the code of two variants says whose folder is gone or that the difference could not be read.
- A run of the device board shows whole lanes, with a hairline where more are.
- The palette offers to disconnect a phone only when one is connected.
- A check or a lane that did not pass is said the same way everywhere in Russian, and a number no longer breaks away from its word.
- The ring of the keyboard around the title of a waiting session keeps its distance from the letters.

## Design
- A door of the strip and a cell of the status bar have no tooltip while what they open is open, and no control of the strip has one while a dialog is open (`strip::doors::hinted`). The door of the side panel keeps its tooltip, because it says what the button does now (Hide or Show).
- A question with two ways to say yes (`dialogs::decide`) is `DECISION_WIDTH` 480 wide; Cancel never goes under the answers.
- A page of the middle that counts its columns takes the width inside its island (`page::within_the_island`), not that of the window.
- A grid that scrolls sideways is cut between two columns and has a hairline at the side where more are.
- A number and the word it counts are joined by a no-break space in sentences that can wrap.
