# Logs of servers

A command that shows the log of a server is written once and starts only on a press. Its errors stand in groups.

## Sub-features

- `logs-add`: a name and a command for the project, each under its label, with an example that says it is one.
- `logs-groups`: errors in groups with a count and the last time.
- `logs-question`: says when the command asks something in its terminal.
- `logs-ssh`: servers of `~/.ssh/config` open from the plus of the terminal.

## How to get to it (user POV)

- Preview, tab `Services`, `On servers`, then `id:add-a-log`. The plus of the tab `Terminal`. The palette by the name of a server.

## Driving it with the driver

One picture: `scripts/play.sh feature server-logs`.

Preconditions:

- Scene `preview` with `USTA_STAGE_SERVICES=far`.

Steps:

- **Groups.** Play `scripts/shots/services-far.txt`. `id:log-groups` holds the kinds with their counts.

## Gotchas

- A connection that ended does not come back by itself.
- Never drive this against a real server of a person.
