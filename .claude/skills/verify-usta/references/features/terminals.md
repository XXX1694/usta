# Terminals

The own shells of the person stand in the panel, in the folder of the session. The screen of the agent comes there only when it is called.

## Sub-features

- `term-shell`: a shell opens at once in the folder of the session; one that did not start says why once, names the folder that is gone, and offers `Restart`.
- `term-tabs`: several tabs, one of them maximized.
- `term-agent`: the screen of Claude Code when it asks there or is called.
- `term-paths`: a path opens its file with `cmd` held.
- `term-outlive`: terminals of agents outlive the window.

## How to get to it (user POV)

- ``ctrl-` `` shows and hides it, ``ctrl-shift-` `` opens another tab. The tab `Terminal`. `Agent terminal` in the palette.

## Driving it with the driver

One picture: `scripts/play.sh feature terminals`.

Preconditions:

- `--data` and a project. In the demo no program runs.

Steps:

- **Shell.** ``key ctrl-` ``, `type pwd`, `key enter`. The folder of the session stands there.
- **Agent.** `key cmd-k`, `type agent terminal`, `key enter`. The screen of Claude Code comes and leaves with the next message.

## Gotchas

- Letters typed there reach a real program. Never point it at a folder that matters.
