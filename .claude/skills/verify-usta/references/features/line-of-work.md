# The line of work

Every request of a chat is a dot on one line under its head, and the shape of the dot says what came of it.

## Sub-features

- `line-signs`: a dot was answered, a ring was edited and not checked, a green disc passed, a red cut fell, a notch below is a commit. What was undone is dim.
- `line-count`: the line says what it is before any pointer: the quiet line under the name of the chat ends with how many messages of yours it holds, `7 messages`. A head too narrow for it lets the count go whole, with its dot, before it cuts the place, and never shows a part of it. A chat nobody asked anything counts nothing; two chats side by side and a chat beside Code have another head.
- `line-state`: the last sign says the same as the word of the session in the list of projects and on Home. While the proof of a turn is being made (up to 3 s) both say that it is at work; a question that changed nothing is answered, whatever the turn before it came to. A chat that asks in words and rests waits for you on the line too.
- `line-turn`: the request at work ends in a turquoise line that grows by the steps of the plan, or by every step that is done.
- `line-hint`: the pointer brings the words of the request, its hour, its check and its files.
- `line-go`: a click leads the chat to the request, the end of the line back to the latest.
- `line-lead`: held and led, the pointer takes the chat from request to request.
- `line-keys`: the line is one stop of the keyboard, and two keys walk through the requests from anywhere in the chat.
- `line-long`: a long talk closes up, and its oldest requests fold into three dots.
- `line-home`: a row of Home draws the last ten requests of its session with the same signs.
- `line-morning`: what the queue did in the night is drawn with the same signs.
- `line-edits`: going to a request also shows the edits of that request in `Changes`, and `All changes` or `Esc` brings the edits of now back.
- `line-broke`: the search for what broke a check walks over the line.
- `line-absent`: where there is no line the row of the steps of the plan stays.

## How to get to it (user POV)

- Under the head of an open chat, from its first request on.
- `cmd-alt-up` and `cmd-alt-down`, `Previous request` and `Next request` in the palette.

## Driving it with the driver

One picture: `scripts/play.sh feature line-of-work`.

Preconditions:

- Scene `chat`: four requests, the last one at work.

Steps:

- **Look.** The line `id:line-of-work` lies on the rule under the head, and the line under the name `id:session-name` ends with `4 messages`.
- **Ask.** `move id:line-of-work`, `wait 900`. The hint `id:line-of-work-told` stands under the line.
- **Go.** `click id:line-of-work`. The chat stands at the request, and `id:jump-to-latest` is there.
- **Walk.** `key cmd-alt-up`, then `key cmd-alt-down`. The chat goes one request back and one on.
- **What fell.** Scene `broke`: the last sign is a red cut.
- **Edits of a request.** `key cmd-shift-g`, then `key cmd-alt-up` twice (`scripts/shots/line-edits.txt`). `id:edits-of-a-request` stands in the panel.
- **The search.** Scene `broke-seeks`: a ring runs over the line.

## Gotchas

- Two chats side by side, a chat beside Code and a shell have no line. The row of the steps stands there instead.
- A check that the agent ran itself is known for the last twenty requests. An older one keeps the ring, and its hint does not speak of checks.
- A message that only says `continue` is no request of its own.
