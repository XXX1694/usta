## Changelog

- A message can reach the agent while it works: ⌘Enter, or the flash beside Send, and Claude reads it in the same turn. Enter puts it into the queue as before, and "Send now" over the queue does the same for the first one that waits.

## Progress

- Б-89: Enter keeps a message in the queue of Usta until the turn is over; force types it into Claude Code and presses `Ctrl+X Ctrl+S`, its documented `chat:sendNow`, instead of Enter (2.1.275 and later). Claude Code decides what happens to the work: commands and subagents go on in the background, an answer half written is cut off. An older or unknown version and a guest agent get the way that was already proven: Escape, then the message first in the queue. Commands (`/`, `!`, `#`) are never forced, because Claude Code holds them until the end of the turn whatever is pressed. Tests: `composer_force`, `composer_queue`, `composer_keys`, `composer_stop`. Not seen live with a signed-in Claude Code yet.

## Design

- Two ways out of the message box while the agent works: the word `Send` puts the message into the queue, the flash beside it sends it into the turn. The flash is quiet, has no word and says in its tooltip what happens to the work. Over the queue the same act is the word `Send now`: muted while the turn goes on, bright when the queue is held.
