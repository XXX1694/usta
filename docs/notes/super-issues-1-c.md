## Changelog

- A message can reach the agent while it works: ⌘Enter, or the flash beside Send, and Claude reads it in the same turn. Enter puts it into the queue as before, and "Send now" over the queue does the same for the first one that waits.
- ⌘F finds words in the whole conversation, also in earlier pages and in folded lines, with a count and ⌘G to go on.
- A whole conversation can be copied or saved as Markdown from the menu of a session and from ⌘K, without keys and home folders.
- Frequent requests can be saved, for every project or for one. They wait in an empty chat, in the form of the queue and in ⌘K, and a press puts one into the message without sending it.

## Progress

- Б-89: Enter keeps a message in the queue of Usta until the turn is over; force types it into Claude Code and presses `Ctrl+X Ctrl+S`, its documented `chat:sendNow`, instead of Enter (2.1.275 and later). Claude Code decides what happens to the work: commands and subagents go on in the background, an answer half written is cut off. An older or unknown version and a guest agent get the way that was already proven: Escape, then the message first in the queue. Commands (`/`, `!`, `#`) are never forced, because Claude Code holds them until the end of the turn whatever is pressed. Tests: `composer_force`, `composer_queue`, `composer_keys`, `composer_stop`. Not seen live with a signed-in Claude Code yet.
- Б-53: the search reads the conversation from the history in the background and builds the same rows the chat shows, so earlier pages and packed conversations are found without being on the screen; going to a place brings its page. Words are counted as they are read: marks of Markdown do not count, of a folded line what it shows when it is open. Not searched: drawings, cards of the device board, rules. What the agent says meanwhile is counted after two seconds and the place stays. `cmd-shift-g` belongs to the search only while it is open.
- Б-54: copying and saving read the same whole conversation. Keys go through `veil::without_keys`, places of the machine through `without_the_machine` as in "Copy details". The output of commands is not written, only one line for each act.
- Б-55: saved requests live in `saved-prompts.json` beside the settings, not in the database, so no schema changes and an older host stays usable. A file that cannot be read is put aside, never overwritten. At most 200, each up to 20 000 letters. A text that `veil` finds a key in is refused.

## Design

- Two ways out of the message box while the agent works: the word `Send` puts the message into the queue, the flash beside it sends it into the turn. The flash is quiet, has no word and says in its tooltip what happens to the work. Over the queue the same act is the word `Send now`: muted while the turn goes on, bright when the queue is held.
- The search of a chat is one quiet line over the conversation, like that of a file: the field, the count, up, down, close. Found places have the same two grounds as in the code.
- Saved requests take the place of the three examples in an empty chat, at most five rows with a bookmark; the rest are in the search. With nothing saved nothing changes.
