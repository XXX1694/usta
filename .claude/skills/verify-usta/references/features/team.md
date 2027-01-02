# The team

When one agent sends others, a tab shows who called whom, what each does, for how long and what it brought, and opens over the whole window as a score in time.

## Sub-features

- `team-tab`: a tab that comes with the first helpers.
- `team-member`: a click opens the task, steps, report and files of one agent. Its report and the reason it fell stand once, not again under `Messages`. One that failed says there why it fell and what comes next; when nobody leads it any more, `Ask to start again` writes a request for the main agent into the message box and sends nothing.
- `team-answer`: answers a request of a helper beside the list. In a low window the list ends with `4 more`; who waits for the person or failed is never among those.
- `team-score`: the whole window as bars over time. The pointer over the bars shows its moment on the ruler and turns nothing back.
- `team-past`: pulling the line back shows how the work went.
- `team-messages`: what the agents wrote to each other.
- `team-shared-file`: names a file that two of them changed.

## How to get to it (user POV)

- `cmd-shift-t`, the tab `Team` of the panel, `Show the team` in the chat (in Russian the tab is `Агенты`: `Команда` is only a command of the terminal), `View` > `Team`.

## Driving it with the driver

One picture: `scripts/play.sh feature team`.

Preconditions:

- Scenes `team`, `team-one`, `team-named`, `team-long`, `team-crowd`.

Steps:

- **Open one.** In `team`, `key cmd-shift-t`, `key down`, `key enter`. The page of the member opens.
- **One that failed.** In `team`, `next 4`, open the agent with the cross. While the main agent works the page says that it decides; `Ask to start again` comes when its turn has ended.
- **Whole window.** Play `scripts/shots/score.txt`. The bars of all agents stand on one scale.
- **Back in time.** Play `scripts/shots/score-past.txt`. `key left` moves the line, `key escape` returns to now.

## Gotchas

- Without helpers `cmd-shift-t` answers with a note and opens nothing.
- Claude itself is named and never counted among the agents.
- An agent that is woken after Usta was started again works on in the team it left, under its task: who it was is read from the history. No scene restarts Usta; `woken::` in `ade-bridge` holds it.
