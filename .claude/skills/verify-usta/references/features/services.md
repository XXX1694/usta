# Services

The containers of the compose file of a project: what is healthy, what fell, their ports and logs. One press gives an error to Claude.

## Sub-features

- `serv-list`: state and port of every service. In a narrow panel the state stands whole under the name. A service that answers your network says `open to your network` on a second line.
- `serv-start`: starts, stops and restarts in a terminal that is seen.
- `serv-danger`: names before the first start what is dangerous in the file.
- `serv-port`: says who holds a taken port.
- `serv-others`: asks before stopping what another session needs.
- `serv-log`: the log with `Errors` alone. It takes what the list leaves: the log gives way first, and the row whose log is open stays whole above it.
- `serv-give`: gives the log to Claude without its keys.

## How to get to it (user POV)

- Preview, tab `Services`. The services cell of the bar, `Services` in the palette.

## Driving it with the driver

One picture: `scripts/play.sh feature services`.

Preconditions:

- Scene `preview` with `USTA_STAGE_SERVICES=well`, `fell`, `taken`, `asks`, `off`, `far`, `linked` or `namesake`.

Steps:

- **States.** Play `scripts/shots/services-well.txt`, `services-fell.txt`, `services-taken.txt`, `services-off.txt`. Each names the state in words.
- **First start.** Play `scripts/shots/services-asks.txt`. `id:services-question` lists what the file may do.

## Gotchas

- A project without a compose file has no tab.
- Docker is asked only while the tab is in view.
- A run beside a real Docker touches only containers made for it.
