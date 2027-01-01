# Connections

What Claude and Usta are connected with: GitHub, GitLab, Docker, Linear, Jira, Sentry, Figma. Usta shows the command that connects the rest and keeps no sign-in.

## Sub-features

- `conn-check`: asks nobody before `Check` is pressed.
- `conn-add`: shows the whole command before it runs.
- `conn-sentry`: Sentry only for one project.
- `conn-sign`: in the head of a session, `MCP: 3 connected` or `MCP: 1 needs a sign-in`, from the last check of its project. Without a check, after one that failed and with no servers it is not there. A click opens `Settings` > `Connections` of that project. In a narrow head it is a plug alone.

## How to get to it (user POV)

- `Settings` > `Connections`, `Connections` in the palette, the sign in the head of a session.

## Driving it with the driver

One picture: `scripts/feature.sh connections`.

Preconditions:

- Scene `preview` with `USTA_STAGE_SERVICES=linked`.

Steps:

- **List.** Play `scripts/shots/connections.txt`, then scroll to the chapter. Each row says a state in words.
- **Sign.** The same scene shows it in the head of the session, `id:session-mcp`. Click it.

## Gotchas

- `Check` starts the MCP servers of the project.
- A sign-in was never done here: Linear, Jira and Sentry are proven with a pretended `claude` only.
