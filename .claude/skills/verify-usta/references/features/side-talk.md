# A question on the side

Asks Claude something while the agent works. The answer stands in a small sheet and does not become part of the conversation.

## Sub-features

- `side-ask`: asks through `/btw` of Claude Code.
- `side-draft`: puts aside what stands in the line of the terminal and brings it back.
- `side-silent`: says when no answer came.

## How to get to it (user POV)

- `cmd-shift-l`, `Ask on the side` in the plus of the message box, `/btw` and a question in the box.

## Driving it with the driver

One picture: `scripts/play.sh feature side-talk`.

Preconditions:

- Scene `chat`.

Steps:

- **Open.** `key cmd-shift-l`. The sheet `id:side-sheet` stands over the line that says what the agent does, the keyboard in `id:side-field`.
- **Ask.** `type what is left?`, `key enter`. In the demo a ready answer comes into `id:side-answers`.
- **Close.** `key escape`. The keyboard is back in the box.

## Gotchas

- Nothing is asked while the agent waits for an answer of the person.
- In the code `cmd-shift-l` chooses every same word.
