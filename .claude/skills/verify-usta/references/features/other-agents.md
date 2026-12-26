# Other agents

Beside Claude Code a session can run Codex or a plain shell in its terminal. An agent that speaks ACP, such as Gemini CLI, gets the same chat, cards and checks behind a door.

Behind the door `Acp`, not in a release yet: `agent-gemini`, `agent-own`, `agent-lacks`, `agent-checked`.

## Sub-features

- `agent-shell` a session that is a shell.
- `agent-codex` Codex in its terminal, without a chat.
- `agent-gemini` Gemini CLI in the chat, under the same guard.
- `agent-own` `Another agent…` takes a name and a command.
- `agent-lacks` shows nothing an agent cannot do.
- `agent-checked` the checks and the proof are the same for every agent.

## How to get to it (user POV)

- `New session` > the line of choices > `Agent`.

## Driving it with the driver

Preconditions:

- The door `Acp` is shut in a release. A debug build opens it with `USTA_GUESTS=1`, and only while the host is on.
- Scenes `guest`, `guest-poor`, `guest-asks`, `guest-stopped` show the chat of such an agent.

Steps:

- **Menu.** Play `scripts/shots/agents-menu.txt`. Claude Code, Gemini CLI, Codex, Shell and `Another agent…` stand in the list.
- **Ask.** Open scene `guest-asks`. The card shows the whole command and no `Allow always`.

## Gotchas

- Codex and a shell have no hooks: no cards, no checks, no proof.
- No live Gemini was ever seen with this. The pretended agents are `pretend` and `as_gemini` of the tests of `ade-acp`.
