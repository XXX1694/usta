# Connections

What Claude and Usta are connected with: GitHub, GitLab, Docker, and every MCP server of the chosen project as a card. Usta shows the command that connects the rest and keeps no sign-in.

## Sub-features

- `conn-check`: asks nobody before `Check` is pressed. Once checked, the head says `<project> · checked at <time>` and the button is `Check again`. Without a project there is `Add project…` instead. Before the first check only the head says so, the rows stay quiet.
- `conn-add`: shows the whole command before it runs.
- `conn-sentry`: Sentry only for one project.
- `conn-cards`: after `Check` every MCP server of the project is a card under a hairline: a sign and its state in words, one of eight, with the step that helps (`Sign in…`, `Check again`, `Open terminal`); below it where it comes from (the project, mine, mine in this project, a plugin, the organization, a connector of claude.ai), how Claude reaches it (`HTTP`, `SSE`, `WebSocket`, `stdio`; the server of Usta itself names none) and its host or program, never a key; what Claude said about an error stands under that. Linear, Jira, Sentry and Figma that are not there stay rows with `Connect…`. The server of Usta itself is always the last card, `Built in`, `Usta’s own`. Usta hands it to a session at its start, so a server that Claude lists under the name `usta` is somebody else’s: it has a card of its own with its source and its address and says `Not Usta’s own server, although it carries the name`. A name that looks like it (`usta__x`, `usta-tools`, `usta2`, a letter of another alphabet, which is written out: `ust⟨U+0430⟩`) says `Not Usta’s own server, although its name looks like Usta’s`. A mark nobody sees in a name, of a server or of a tool, is written out (`usta⟨U+200B⟩`). Nothing is switched on or off here.
- `conn-tools`: `Count the tools` under the cards asks Claude Code once, and only on that press; the line beside it says that a count starts the servers and asks Claude once. In a folder nobody trusted the button is not there. Then a card says how many tools its server has and what they weigh, and unfolds into them: the name, `reads, by its name`, `changes` or `may change` by the rule of `card-server`, and its tokens. A connected server without one says so; where the list cannot be had, `The list of tools is not available`. The tools of Usta are known without a count and are told in words.
- `conn-sign`: in the head of a session, `MCP: 3 connected` or `MCP: 1 needs a sign-in`, from the last check of its project. Every server Claude lists is counted, also one named `usta`. Without a check, after one that failed and with no servers it is not there. A click opens `Settings` > `Connections` of that project. In a narrow head it is a plug alone, and its tooltip says the state.

## How to get to it (user POV)

- `Settings` > `Connections`, `Connections` in the palette, the sign in the head of a session.

## Driving it with the driver

One picture: `scripts/play.sh feature connections`.

Preconditions:

- Scene `preview` with `USTA_STAGE_SERVICES=linked`.

Steps:

- **List.** Play `scripts/shots/connections.txt`, then scroll to the chapter. Each row and each card says a state in words.
- **Tools.** `click id:connection-tools-Sentry` unfolds the tools of Sentry, the same click folds them.
- **Sign.** The same scene shows it in the head of the session, `id:session-mcp`. Click it.
- **A namesake.** `USTA_STAGE_SERVICES=namesake` is `linked` with two more servers of the project, one named `usta` and one `usta__x`. Play `scripts/shots/connections-namesake.txt`: their cards are `id:connection-mcp-usta` and `id:connection-mcp-usta__x`, the one of Usta itself `id:connection-built-in`.

## Gotchas

- `Check` starts the MCP servers of the project, and so does `Count the tools`. The scene is pretended: both buttons do nothing there, the count stands as if it was made.
- The tools and their weights come from Claude Code (`claude -p "/context"`), so there is no description of a tool of others, only its name. A real count of a real server was not seen here.
- A sign-in was never done here: Linear, Jira and Sentry are proven with a pretended `claude` only.
