# Message box

The box under the chat is an island of its own. It takes words, files, commands and a goal, waits when the agent is not ready, and holds the choice of model, effort and permissions.

## Sub-features

- `box-island`: the box lies on a sheet of its own under the chat, as wide as the chat and a gap below it. A click anywhere on that sheet, its margins and its lower rim too, puts the keyboard into the box. Its hairline takes the accent while the keyboard is there, under a card that waits too, and the box draws no line of its own. A question of the agent grows out of it (`card-below`). A chat shown beside the code keeps the box at its foot as before.
- `box-send`: Enter sends. A session that has ended goes on with the message.
- `box-queue`: a message for a busy agent waits in sight; `cmd-enter` sends it at once.
- `box-draft`: every session keeps its draft, also after a restart.
- `box-recall`: `up` brings back earlier messages. While a question stands under the chat `up` in an empty box goes to its answers instead (`card-below`).
- `box-change`: a sent message can be changed and sent again.
- `box-stop`: stops the agent.
- `box-files`: files and pictures by drop, by `cmd-u` or by `cmd-v`, as tiles.
- `box-slash`: `/` lists the commands of Claude Code that Usta knows.
- `box-choices`: one line, `Opus · High · Auto`, opens model, effort and permissions and says on hover what the three are.
- `box-goal`: work until something is done: `/goal`, with its state, its stop and a way back.
- `box-clear`: compacts the context or clears the conversation.
- `box-voice`: hold F4 or the microphone to dictate; on release the words enter the box and are not sent. The first time downloads a language pack with progress and cancel; without a microphone or permission the box stays usable and the reason is shown.

## How to get to it (user POV)

- `cmd-l` puts the keyboard there. A click on a session does it too.
- The plus holds `Add files…`, the goal, `Ask on the side`, `Compact context`, `Review changes`, `Security review`, `Write CLAUDE.md`, `Clear conversation`.
- Hold F4 or the microphone mark next to the plus to talk; release to put the text in.
- `escape` in the box or `cmd-shift-.` anywhere stops the agent.

## Driving it with the driver

One picture: `scripts/feature.sh message-box`.

Preconditions:

- Scene `chat`.

Steps:

- **Choices.** `click id:composer-choices` or `key cmd-shift-e`. The popover `id:choices-popover` holds the three.
- **Commands.** `click id:composer`, `type /`. `id:slash-list` shows the commands; `key escape` closes it.
- **Files.** `carry 700 400 /tmp/a.png`, then `carry drop`. A tile stands in `id:shelf` over the words.

## Gotchas

- While a card waits for an answer nothing is typed into the agent. Answer the card first.
- `type` sends letters, `key enter` sends the message. In a demo nobody answers.
- `cmd-l` in the code gives the chosen lines to the message instead.
