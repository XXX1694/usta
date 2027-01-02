## Changelog

- The night on Home is one sheet: the hours on top, one line for now through every task, and the names whole. The queue and the schedules are one sheet each as well.
- Home says a thing once: the limits stand in the strip and not again in the overview, and the overview does not count the queue that stands beside it.
- The queue tells a forecast only when it has enough to go by, and says one number when both ends of it are the same.
- A task of a schedule says its day and its hour whole.
- The marks of time over the agents of a turn no longer run into each other.
- A task that committed a private file says so in its row also when it was the only one of the night, and the time of an absence is never cut.
- The scene of a merge conflict in the demo works again some days after it was first opened.

## Progress

- The queue kept a line "Too little data for a forecast" for as long as fewer than five tasks were finished on a model, which is weeks for most people. It says nothing until it knows: `forecast::told` is `None`, and the two sentences are gone.
- On a morning after a night with a failed step the sentence of Home counts that step and the capsule of the lane does not. The capsule now has no number on such a morning. The strip still counts the sessions that wait and not the steps of the night, as before.
- All good tasks of a night used to fold away in a low window and leave the hours over nothing. A night folds only while one of its tasks stays in sight.
- The drawing of the night from before the line of work, and its empty lane for signs, are gone.
- The folder of a demo scene lies in the temporary folder of macOS, which deletes single files after three days and left a `.git` without its objects; `stage/table.rs` took that for a whole project for ever. It now asks git whether the folder holds together, and lays it aside first and moves it into place. The folder has an author of its own, so the scene also stands on a Mac where git knows nobody.

## Design

- **What belongs to one heading lies on one sheet.** The night, the queue and the schedules of Home are rows joined by `surface::Joint` (`Item::joint`), with no hairline between them; a session stays an island of its own. `Joint::at(place, of)` names the joint of a row.
- The names of a night take `night::NAME_SHARE` of the sheet, at least `home::NAME`; the sheet has no lane for signs, so names start on the line of every card.
- A number or a switch in the margin of a row stands on the line of its name, not in the middle of the row.
- The overview leaves out what the page says elsewhere: the limits while the strip says them (`strip::LIMITS_FROM`), and the queue.
- A private file in a commit ends its line in the quiet sign and never in the green one.
- The lane of signs on Home (`home::SIGNS`) grows with the text. The answers under a collision are `Warn`, `Open`, `Hide`: what they do to both sessions stands in the tooltip, so they fit a lane at 130 %.
- While a row of a joined sheet comes, leaves or folds, the sheet stands from the first frame and only the words fade (`home/sheeted.rs`): what lies beneath is as dense as the row still lacks, so the glass keeps one tone.
