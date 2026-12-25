# A sent message can be selected, copied and changed

For the changelog:
- The text of your own message is selected with the mouse and copied, as the answers of Claude are. A right click copies the whole of it.
- "Edit message": the pencil beside the time, or the menu of the message. The text and its files come back into the field, the draft that stood there waits and returns when the message is sent or left as it was (×, Esc). While Claude still works on that message the button says "Stop and send" and does so in that order.
- ↑ in an empty field has always brought back what was sent; the empty field says so once.

For the design:
- `SelectableText` a paragraph, contained in its message (`contain_text_selection`): a drag from a message never reaches the answers, their orders are counted differently.
- The acts of a message stand to the left of its hour (`session/message_acts.rs`, `acts`): the pencil, then the return of files, then the hour. In a narrow chat they take the place of the hour while the row is pointed at.
- `Changing` is kept with the unsent words, so a restart loses neither the change nor the draft under it.
- Stop and send goes through the queue (`queue_first`): the message leaves when the agent is known to have stopped, never before.
- After a change is sent, Enter is spent for a second: the draft that came back is not sent by a double Enter.
- In an opened paste of over 60 rows only the rows on the screen are selected; "Copy message" takes all of it.
