## Changelog

- The first line of a chat that is cut by the top edge stays covered. It flashed without an end and kept the window drawing.
- The message Usta suggests for a commit never comes from what an agent replied to your refusal or to your answer. When it said nothing of its edits before that, the field stays empty.
- The status bar says "4 sessions working" where there is room, so it is not read as the count of agents beside it.
- The line of a team says who is at work in the narrowest chat too: "1 needs you, 1 at work, 1 failed".
- In a narrow chat the lines an agent changed stand right after the words of what it did.
- A question that goes on below its island ends with one line, not two.
- "Save the message" in the menu of the message box has a sign like the lines around it.
- After files went back the button always says "Undo the return", also beside the count of your own edits.
- Going back in a low window: the line of files that stay says in its tooltip why each of them does.

## Progress

- The kit finds no letter outside the mask a text was painted with (`gpui-base` `hit_test::source_hit`), so a line that was covered was not found in the next frame and was drawn again. `session/edge.rs` remembers the line it covered, `first_line::` holds that the chat asks for no frames at rest.
- The task still names a commit when the agent said nothing after its edits, as `commit-and-push.md` has it; only after a refusal or an answer the field stays empty.
