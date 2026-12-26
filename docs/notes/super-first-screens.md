## Changelog

### Changed

- A request offers "Allow always" only when there is something to remember, and it stands last, so Allow, Deny and Reply are always in the same place.
- A task for the night has its hour from the start: 02:00 stands there as a value. After "Add to the queue" the form closes and the new task is in sight, and beside the hour it says what the Mac needs.
- Search shows the lines of the project at once when a word stands only in the text of the files. "Nothing with …" now means that it is nowhere.
- The strip over a file asks "Turn on code checks?" and names the program that will run.
- The preview offers the command Usta knows for any project, not only for a site: one press starts it, and nothing else is approved.
- The demo names the button to press, begins by itself when nobody touches it for eight seconds, and speaks the language of Usta: the task, the answers, the question.
- Before the first session Home asks "What should Claude do in harbor?" and no longer says that nothing is running.
- A folded project shows its arrow all the time and says how many sessions it holds.
- Escape leaves Settings and goes back to where you were.

### Fixed

- In the form of a task an error about the hour stands under the hour and goes away with the first letter that mends it.

## Design

- The answers of a request stand in one order: Allow, Deny, Reply, then what changes the mode, and what is remembered ("Allow always") last with its sentence under it. Where Claude Code offers nothing to remember, the button and its sentence are not there. This takes the place of "Allow, Deny, Always allow, Reply".
- A form that adds closes when it is done, and what was added is seen: on Home the queue is unfolded, elsewhere a toast names it and leads there. The list "In the queue now" and its Undo inside the form are gone, a task is taken back in its row.
- A grey example in a field is never something that could be taken for a choice: an hour is a value.
- A strip over a file is never cut: what is asked goes on in the next line.
- What a project can run is offered in the preview with the whole command beside one button (`about_an_app_that_never_ran`), for a site, a server and a phone alike. A command that comes with the project still waits for its approval on the page of the project.
- A folded line with sessions keeps its arrow and a number; an unfolded one shows its arrow under the pointer, as before.
- Escape on Settings: in a field it leaves the field, then it leaves the page.

## Progress

- 2026-12-26. **The first day, the screens** (R-02). The minute of the demo has 35 phrases in `words/demo.toml` (`minute_…`); its script stays in English and `demo/scene/tongue.rs` finds each phrase by its English text. `the_minute_is_told_in_the_tongue_of_the_window` holds the two together. What the neighbours of the demo did before it began, their own chats, stays in English.
- The palette turns to the text only when neither a name, a conversation nor a decision has the word. A new file is offered only when the text has nothing either and the words may be a name; an Enter that was pressed before the answer never makes one.
