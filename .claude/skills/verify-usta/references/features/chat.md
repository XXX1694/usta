# The conversation

The chat reads like a page: the message is a chapter, the answer is text, what was done stands between them in quiet lines that unfold.

## Sub-features

- `chat-text`: text, tables and code of the agent; links open web addresses only.
- `chat-steps`: what was done, in plain words, unfolds in place.
- `chat-mcp`: a call of an MCP server says whether it runs, waits for your permission, is done or failed, and how long it took. Unfolded: server and tool, who called it (the main agent or a helper), what went in and what came back or the error; long parts are cut, `Show whole` shows all, keys and passwords stay hidden. A folded step counts the errors of MCP.
- `chat-calls`: `MCP calls of this conversation` in `cmd-k`, or the plug in the bar of `cmd-f`, leaves only the calls of MCP servers in the place of the chat, by the time they began, also those of pages not read yet and of helpers. The bar counts them, the failed ones and the time they took together; where the bar is narrow whole parts go, the time first, then the failed ones, never the count, and the tooltip keeps the whole sentence. It narrows them to one server and to `Errors only`. A call is the same row as in the chat and unfolds the same way. `escape` or the cross gives the chat back.
- `chat-line`: one line with the eagle says what is done now and for how long; when the words or the step change, the beginning they keep stands, the end that changed leaves upwards and only then the new end comes from below.
- `chat-helpers`: every helper has an entry with its role, steps and report.
- `chat-tasks`: the task list of the agent stands pinned on top.
- `chat-long`: a long chat opens at its end at once.
- `chat-find`: `cmd-f` finds words in the whole conversation, also in pages not read yet and in lines that are folded; the count says `2 of 7`, `cmd-g`, Enter, `cmd-shift-g` and `shift-enter` go round, a folded line opens, `escape` closes. On the page of the code `cmd-f` finds in the file.
- `chat-as-text`: `Copy conversation` and `Save as Markdown…` give the whole conversation in its order: messages, answers and one line for each act, without keys and home folders.
- `chat-still`: nothing that comes or goes moves the line that is read.
- `chat-pictures`: sent pictures open large.
- `chat-paths`: a path in an answer or in an output opens the file.
- `chat-copy`: copies a message or a selection.
- `chat-goal-reached`: says `Goal reached` once, with the time it took.

## How to get to it (user POV)

- Open any session. `id:jump-to-latest` leads to the end; it is there only while the last line is out of sight.
- `cmd-f` in the chat; `Copy conversation` and `Save as Markdown…` stand in the menu of a session and in `cmd-k`.
- `MCP calls of this conversation` in `cmd-k`, or `cmd-f` and then the plug, `id:chat-find-calls`.

## Driving it with the driver

One picture: `scripts/play.sh feature chat`.

Preconditions:

- Scene `chat`; `long` for a long one, `chat-start` for an empty one, `asking` for the moment before a question.

Steps:

- **Unfold.** `click` a row of the feed or walk with `tab` and `key down`, then `key enter`. The detail stands under it.
- **Far up.** In scene `long`, `scroll id:session-timeline 0 4000`. Earlier pages come and the read line stays.
- **Find.** In scene `long`, `key cmd-f`, `type total`. `id:chat-find-count` says which place of how many, `key cmd-g` goes on.
- **A call of a server.** `click` a row with the plug. The detail begins with `server: tool`, `Input` and `Answer` or `Error` follow; `Show whole` stands under a long one.
- **Only the calls.** In scene `preview` with `USTA_STAGE_SERVICES=linked`, `key cmd-f`, `click id:chat-find-calls`. `id:chat-calls-count` says how many and how long, `click id:chat-calls-failed` leaves the failed ones, `click id:chat-calls-close` gives the chat back.
- **Next step.** `next 1` plays one step of the scene. The line over the box changes its words.

## Gotchas

- `next` works only in a scene with steps left.
- Not every step of an agent is a row: work of one kind joins into one line. A joined line of several acts gives up whole acts where the chat is narrow, the last one first, never half of a word; its tooltip and the screen reader keep the whole sentence.
- What a drawing, a card of the device board or a rule says is not searched, and of a long output only what the unfolded line shows.
- What a command prints of a private file never stands here, only in the terminal.
- The calls are read from the whole conversation two seconds after it changed, as find does, and what is shown stays meanwhile: a new call joins after that breath, a call that ends says so at once. Every row is built in every frame, so a conversation with thousands of calls is slow with them open.
