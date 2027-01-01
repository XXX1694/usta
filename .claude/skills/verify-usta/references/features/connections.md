# Connections

What Claude and Usta are connected with: GitHub, GitLab, Docker, Linear, Jira, Sentry, Figma. Usta shows the command that connects the rest and keeps no sign-in.

## Sub-features

- `conn-check`: asks nobody before `Check` is pressed.
- `conn-add`: shows the whole command before it runs.
- `conn-sentry`: Sentry only for one project.

## How to get to it (user POV)

- `Settings` > `Connections`, `Connections` in the palette.

## Driving it with the driver

One picture: `scripts/play.sh feature connections`.

Preconditions:

- Scene `preview` with `USTA_STAGE_SERVICES=linked`.

Steps:

- **List.** Play `scripts/shots/connections.txt`, then scroll to the chapter. Each row says a state in words.

## Gotchas

- `Check` starts the MCP servers of the project.
- A sign-in was never done here: Linear, Jira and Sentry are proven with a pretended `claude` only.
