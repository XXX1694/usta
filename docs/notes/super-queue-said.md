## Progress

- 2026-12-25. **Messages that wait in a chat go out without a window (piece 9).** While a window is open it sends them itself, as before. When the last one is gone the host takes over: every 2 s it looks at the messages kept in `unsent`, and types the next one when the agent of that chat rests, shows no menu, has no trouble and is not at a task of the queue. A message is marked as on its way in the same row before a key is pressed, so a window that comes back does not send it again; after a fall of the host the transcript says whether it arrived.
- What the person held back with Stop stays held after a restart too (`Unsent::is_held`).
- A message Claude Code did not take is put into the chat with its text, the ones after it wait for the person.
- Decided: the sender changes with the presence of a window, the queue itself did not move into the driver. One sender at a time either way, and the screen stays as it is. To take it back: remove `says_what_waits` from the driver's round.
