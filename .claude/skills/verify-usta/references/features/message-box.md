# Message box

The box under the chat is an island of its own. It takes words, files, commands and a goal, waits when the agent is not ready, and holds the choice of model, effort and permissions.

## Sub-features

- `box-island`: the box lies on a sheet of its own under the chat, as wide as the chat and a gap below it. A click anywhere on that sheet, its margins and its lower rim too, puts the keyboard into the box. Its hairline takes the accent while the keyboard is there, under a card that waits too, and the box draws no line of its own. A question of the agent grows out of it (`card-below`). A chat shown beside the code keeps the box at its foot as before.
- `box-send`: Enter sends. A session that has ended goes on with the message.
- `box-queue`: Enter while the agent works puts the message into the queue of Usta. It waits in sight and goes when the turn is over.
- `box-force`: `cmd-enter` or the flash beside `Send` sends the message at once, and `Send now` over the queue does it for the first that waits. Claude reads it in the same turn: a running command goes on in the background, an answer half written is cut off. A Claude Code older than 2.1.275, one whose version is not known, and a guest agent are stopped first and hear it next; while such an agent asks something the message waits in the queue. The rest of the queue stays where it is. A card that waits holds both ways.
- `box-saved`: a text is saved from the plus or from the menu of a message, for every project or for one. Saved requests stand in an empty chat, in the form of the queue and in `cmd-k`; a press puts one into the box beside the draft and sends nothing. Removing one can be taken back, a text that looks like a key is refused.
- `box-draft`: every session keeps its draft, also after a restart.
- `box-recall`: `up` in an empty box takes the last message out of the queue and puts it back into the box, with its files; with nothing in the queue it brings back earlier messages. While a question stands under the chat `up` in an empty box goes to its answers instead (`card-below`).
- `box-change`: a sent message can be changed and sent again.
- `box-stop`: stops the agent.
- `box-files`: files and pictures by drop, by `cmd-u` or by `cmd-v`, as tiles.
- `box-slash`: `/` lists the commands of Claude Code that Usta knows.
- `box-choices`: one line, `Opus · High · Auto`, opens model, effort and permissions and says on hover what the three are. In a narrow box a word leaves whole: the effort first, then the model, the permissions never; the tooltip then says all three.
- `box-goal`: work until something is done: `/goal`, with its state, its stop and a way back.
- `box-clear`: compacts the context or clears the conversation.
- `box-voice`: ⌘D, F4 or a click on the microphone begins the dictation, the same ends it, and so does Esc. The words stand in the box while the person speaks and are not sent. The first time downloads a language pack with progress and cancel; without a microphone or permission the box stays usable and the reason is shown.

## How to get to it (user POV)

- `cmd-l` puts the keyboard there. A click on a session does it too.
- The plus holds `Add files…`, `Start goal`, `Ask on the side`, `Compact context`, `Review changes`, `Security review`, `Write CLAUDE.md`, `Clear conversation`.
- `Save as a request` stands in the plus while something is written, and in the menu of a sent message.
- Press ⌘D anywhere in the window, or click the microphone mark next to the plus, and talk; press again to end.
- `escape` in the box or `cmd-shift-.` anywhere stops the agent.

## Driving it with the driver

One picture: `scripts/play.sh feature message-box`.

Preconditions:

- Scene `chat`.

Steps:

- **Choices.** `click id:composer-choices` or `key cmd-shift-e`. The popover `id:choices-popover` holds the three.
- **Commands.** `click id:composer`, `type /`. `id:slash-list` shows the commands; `key escape` closes it.
- **Force.** In a session whose agent works, `click id:composer`, `type use cents`. `id:composer-at-once` stands beside `Send` and its tooltip says what happens; over a queue `id:composer-queue-at-once` sends the first.
- **Files.** `carry 700 400 /tmp/a.png`, then `carry drop`. A tile stands in `id:shelf` over the words.

## Gotchas

- While a card waits for an answer nothing is typed into the agent. Answer the card first.
- `type` sends letters, `key enter` sends the message. In a demo nobody answers.
- `cmd-l` in the code gives the chosen lines to the message instead.
