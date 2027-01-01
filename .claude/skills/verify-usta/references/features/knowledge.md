# Knowledge

Everything Claude reads before the first word stands in one place, with its weight in tokens and whose it is: rules, memory, skills, agents, servers, hooks, decisions.

## Sub-features

- `know-list`: every source with its weight, what did not load says why.
- `know-prices`: under `MCP` stands how many tokens the tool descriptions of each server take, the dearest first, with the sum over them; what is not known is `no data`. `Count the tokens` asks Claude Code, and only then the servers start. A counted server that carries the name of Usta, or a name like it, is a row of its own and says that it is not Usta’s; its weight is never added to the row of Usta’s own server.
- `know-quarrel`: names rules that ask for opposite things and files that are not there.
- `know-write`: one's own files are written right there.
- `know-memory`: the memory of Claude is read, changed and deleted.
- `know-note-line`: a note that Claude would not find gets its line.
- `know-draft`: unsaved words come back.
- `know-decide`: `Save as a decision…` keeps an answer as a file in `.ade/decisions`.

## How to get to it (user POV)

- The page of a project, tab `Knowledge`.
- `Save as a decision…` in the menu of an answer or in the palette.

## Driving it with the driver

One picture: `scripts/play.sh feature knowledge`.

Preconditions:

- Scene `home` for the list, `chat` for a decision.

Steps:

- **List.** Play `scripts/shots/knowledge-plain.txt`. The page says how many tokens a session begins with.
- **Quarrel.** Play `scripts/shots/knowledge-clash.txt`. Two rules stand with what they disagree about.
- **Prices.** `click` the row `MCP`. Every server has its tokens or `no data`; `Count the tokens` stands under them.
- **Memory.** Play `scripts/shots/knowledge-memory.txt`, then `knowledge-remove.txt`. A question stands before the Trash.
- **Decision.** Play `scripts/shots/decision-form.txt`. The form holds what and why.

## Gotchas

- The whole weight is known only after the first session has answered.
- What an organization or a plugin wrote can be read and not changed.
