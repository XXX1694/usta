## Changelog

- The way to the latest message is offered only while the last line of the chat is out of sight.
- An agent that waits for you is never folded away in the list of agents, however low the window is; the finished ones are.
- The field of a reply to a request, and of a note to a step of a plan, grows to four lines; `⇧Enter` begins a new one.
- What you said with a refusal stands under its row in the chat.
- A plan that you sent back wears a pencil, not the sign of a refusal.
- A long `Always allow …` goes on in a second line and no longer touches the edge of the card.
- After a merge the chat says that it was the pull request that was merged, and the files are brought into the project in one word from the button to the line.
- Comparing the code of two variants says when one of them has no worktree, instead of that its folder is gone.

## Progress

- The words of a refusal live in the window (`Cockpit::said_back`) and are gone after Usta is started again: the event of a request has no place for them. To keep them, `TracePayload::Permission` in `ade-core` needs a field and `engine/answers.rs` in `ade-bridge` has to fill it.

## Design

- A way to the end of the chat is offered when the last line is out of sight, not when the list stopped following: the room that `hold` keeps under the last entry is no text.
