# Another agent in the window

- Behind `Part::Acp`: New session has a menu of agents (Claude Code, Gemini CLI, Codex, Shell) and "Another agent…" with a name and a command, kept in `settings.json` as `own_agents`. "Another agent…" on one of your own opens it to be mended, "Remove from the list" takes it away. In a debug build the door opens with `USTA_GUESTS=1`.
- What an agent lacks stands in the form and above the message box with its own words, the command to copy and one button.
- The chat of another agent is the same sheet: its name instead of Claude, one word under the message for its mode, model and effort, which grows at its end as they become known, "May not ask" when nobody knows if it asks. One menu holds them all and scrolls.
- Permissions, Model and Effort leave the palette when the open session cannot do them.
- An agent cut off in the middle of its turn says so and goes on if it can; one that cannot stays to read.
- What it asks to see is offered only while it is not in sight: "See the changes" goes when Changes stands beside the chat.

## Changelog

- Fixed: another agent that writes through a link in the project to a file outside it asks first, even when that file does not exist yet, and the card names the place the link leads to.
