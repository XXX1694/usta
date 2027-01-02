# Other agents

Beside Claude Code a session can run Codex or a plain shell in its terminal. An agent that speaks ACP, such as Gemini CLI, gets the same chat, cards and checks.

## Sub-features

- `agent-shell`: a session that is a shell.
- `agent-codex`: Codex in its terminal, without a chat.
- `agent-gemini`: Gemini CLI in the chat, under the same guard.
- `agent-own`: `Another agent…` takes a name and a command.
- `agent-lacks`: shows nothing an agent cannot do.
- `agent-unasked`: says `Did not ask` about what an agent did without a question, and stops its turn when the guard would have asked.
- `agent-checked`: the checks and the proof are the same for every agent.

## How to get to it (user POV)

- `New session` > the line of choices > `Agent`.

## Driving it with the driver

One picture: `scripts/play.sh feature other-agents`.

Preconditions:

- Scenes `guest`, `guest-poor`, `guest-asks`, `guest-stopped` show the chat of such an agent.

Steps:

- **Menu.** Play `scripts/shots/agents-menu.txt`. Claude Code, Gemini CLI, Codex, Terminal and `Another agent…` stand in the list.
- **Ask.** Open scene `guest-asks`. The card shows the whole command and no `Allow always`.

## Gotchas

- Codex and a shell have no hooks: no cards, no checks, no proof.
- Nobody has tried it with a real sign-in to Gemini yet. The tests of `ade-acp` pretend one that was written after its source.
- With `USTA_HOST=0` only Claude Code, Codex and a shell are offered.
