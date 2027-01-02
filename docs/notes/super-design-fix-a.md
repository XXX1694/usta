## Changelog

- Showing a whole request or making the window larger no longer moves the keyboard from its text to Allow: a space while reading allows nothing.
- Edit message under a refused request brings that message back, not the last one of the queue.
- In the smallest window with large text a request shows who asks and what before anything else; its title is no longer under the edge of the chat.
- A heading of a pull request that needs two lines no longer lies on its title.
- Go back: in a low window what stays as it is takes one line, so the files that are written over come into sight; a list that goes on ends with a whole row and says "More files below".
- Go back: the button that takes the edits of the person away says so: "Go back, undo mine too", and "Undo my edits" when only the person wrote.
- The repair of a pull request says who fixes and how often: "Let Claude fix, up to 3 times…".
- In Russian the way to Developer Mode is named as the iPhone names it, and removing a variant says where its files go.

## Progress

- `scripts/shots.sh` takes its small picture at 880x684, the least window there is. Three scripts of the minute asked for 880x678 and were never played by the default run.
- The tests of the message box read the words that are seen on the choices, not the name that is read aloud.

## Design

- A request that is taller than the chat stands on its head (`cards/tall.rs`), not on its foot: title, command and the first answers are in sight, what widens the permission may lie under the foot, where a hairline says that there is more. The keyboard never stands on an answer out of sight: the chat goes down with it.
- What a list in a question leaves out at its foot goes as a whole row and a word says that there is more (`back/whole.rs`): a hairline between two rows reads as the end, and a group that only calms folds to one line before a group that warns loses its place.
