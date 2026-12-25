## Changelog

- ⌘⇧L asks Claude something on the side while the agent works: the answer comes in a small sheet above the message box and does not become part of the conversation. `/btw` in the message box does the same, it stands in the list of commands.

## Progress

- 2026-12-26. **A question on the side** (`cockpit/side_talk.rs`, door `Part::SideTalk`). It is Claude Code's own `/btw`, typed into the agent's terminal by the press of the person, and nothing else: no request of Usta's own. It answers from what is in the conversation, without tools, mostly from the prompt cache.
- **The answer is not read from the screen.** Claude Code answers with a helper of its own, and `SubagentStop` with an empty `agent_type` brings its last words (documented on the hooks page, seen on 2.1.358 with Haiku, while a command ran: 1.2 s, no line in the transcript, the next turn did not know of it). The bridge tells it as `BusEvent::Whisper`, which nobody keeps.
- **Prompt suggestions are off in the sessions that Usta starts** (`CLAUDE_CODE_ENABLE_PROMPT_SUGGESTION=false`). They end with the same hook, so one could be taken for the answer; nobody sees them in the chat, and each is a request on the plan. To undo: `NO_SUGGESTIONS` in `ade-bridge/src/forwarder.rs`.
- While Claude Code shows its answer over the terminal, messages wait like before a start (`SendBlock::NotHeard`). 400 ms after the answer Usta puts it away with Space (documented) and Ctrl+U, and only when no request is open there. An answer that does not come within 60 s is said, with the way to the terminal.
- Not seen live: the sheet of the terminal itself, that is Space after the answer. A new folder asks whether it is trusted, and that is the person's answer to give. So the door stays shut until somebody has looked once.

## Design

- **The sheet of a question on the side**: popover ground, hairline, `LG`, `width::SIDE_TALK` 380, at the right end of the text above the message box; it moves nothing. Questions in `type_meta` quiet, answers in `type_body`, then the field, copy and a cross. It is summoned by the person and closes with Escape or the same key.
