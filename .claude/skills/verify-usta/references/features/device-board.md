# Scenarios and the device board

What an agent did once and what passed becomes a file and is repeated without a model, on several devices at once, in light and dark, with large text or in another language.

## Sub-features

- `board-save`: keeps a way through the app as `.ade/scenarios/*`.
- `board-run`: runs a scenario on chosen devices and variants.
- `board-lanes`: every device has a lane with its live screen.
- `board-part`: the row where devices part stands out.
- `board-report`: a report with the failed step, its picture and the seconds before.
- `board-secret`: asks for a secret and writes it nowhere.
- `board-takeover`: takes one lane over or stops it.
- `board-give`: gives the conclusion to the agent.

## How to get to it (user POV)

- `cmd-shift-d`, `View` > `Device Board`, `id:preview-board` in Preview.
- The page of a project, tab `Scenarios`. The agent runs one with the tools of Usta. A project folder that is gone is said as the project page says it, with `Find the folder…`; any other reason the scenarios cannot be read is a plain line, the exact words under `Details`. Without a session of the project `Ask the agent` is off: `Start a session first`.

## Driving it with the driver

One picture: `scripts/play.sh feature device-board`.

Preconditions:

- Scenes `board` and `board-report`.

Steps:

- **Going.** Open `board`. Lanes stand side by side, `key down` walks the steps, `key enter` unfolds one.
- **Over.** Open `board-report`. `id:board-conclusion` says how many lanes passed.
- **New run.** In scene `home`, `key cmd-shift-d`. `id:board-scenario` asks for a scenario, `id:board-start` runs it.

## Gotchas

- How many run at once comes from what this Mac carries. The rest waits in a queue that is shown.
- The report in the browser and the agent keep English in every language of the window.
