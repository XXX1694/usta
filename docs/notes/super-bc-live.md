# super/bc-live

## Changelog

### Fixed

- A picture an agent draws is no longer an empty plate when its `<svg>` names its own colour (`fill` or `color`) or writes a link both as `href` and `xlink:href`. Usta wrote such an attribute twice, could not read its own picture and told the agent that you see it.
- A picture that cannot be drawn no longer stands in the chat as an empty plate. One quiet line says so in its place, and `Details` shows the renderer's reason.

### Changed

- An agent whose picture the renderer refuses is told so, with the reason, so that it can draw it again. Before, it heard that you see the picture.

## Progress

- **Б-91, asked of a real agent** (issue #90, 2027-01-01, Claude Code 2.1.358, Opus 5.6, effort high, Auto). The stand: Usta without a window on a store of its own, one session started by Usta itself with a stand-in `claude` that writes down what it was given, then the real `claude -p "<request>"` with exactly that line (mode, model, effort, the orchestrator's words, `--mcp-config`, `--allowedTools` of the four, `--settings` with the hooks), the variable `USTA_SESSION`, `--setting-sources project,local --strict-mcp-config`, in a fresh repository with a project of eight small files. The chat was photographed with the driver, and the share of the plate that is not black was counted.
  - Eleven live runs, 3.24 $ as Claude Code reported. The agent took Usta's tool every time: `draw_picture` for the Russian, English and Kazakh infographic, `draw_chart` for the four numbers in 8 s. Asked to save the infographic, it drew first and then put an SVG, twice also a PNG, into `docs/` through a worker; it wrote no HTML. Every run began with `ToolSearch select:mcp__usta__draw_…`: the tools of a server are deferred, so the agent chooses by the instructions of the server and the names, and reads the descriptions afterwards.
  - **What failed was not the wording.** In three of the first five runs the chat showed an empty plate with a caption. The agent had written `fill="#9b9b9b"` on the root `<svg>`, the cleaner wrote its own `fill` before it, and the renderer refused the picture: `attribute 'fill' is already defined` in the journal. The tool had answered `Drawn: the user sees it now`. `picture::clean` now writes an attribute of an element once: what the picture says about its ink stands in place of the ink of the page, and a link in both spellings is kept once. The same SVG through the tool by hand: 0.0 % of the plate painted before, 5.9 % after. The three requests asked again gave a picture each time.
  - **Not proven: the choice against a real artifact.** `claude -p` offered no `Artifact` tool and no chart of its own (`easel`) in these runs, as the list of tools in the first line of each stream shows; the documentation of Claude Code says that artifacts are off with `-p` and names no switch that turns them on. So nothing competed with Usta's tools. Two more runs had stand-in servers `claude-artifacts`, `visualize` and `easel` beside Usta's, with the words the desktop app of Claude gives its agent where they are known; both times the agent drew with Usta's tool and called none of them. That is a hint, not the proof: a session in a terminal with the person's own plugins was not asked, by the rule of this work.
  - A run costs 0.09 $ for a chart, 0.23 to 0.30 $ for an infographic, about 0.50 $ when it also saves a file.
  - The first journal line is the cheapest sign of this fault: `a picture could not be drawn`.
- **A picture the renderer refuses passes nowhere silently** (issue #90, second round).
  - The tool asks the renderer before it answers. `Toolbox::judges_pictures` takes the verdict as a function, and the window gives it the parser of its own renderer (`drawing::judge`, set in `hearing::settle`), so the tool and the chat cannot disagree. A refusal is an error for the agent with the renderer's words and nothing in the chat: `Not drawn, the user sees nothing: the renderer refuses this picture. It says: … Correct the SVG and call the tool again.` The check runs where the tool answers, on the bridge's threads, never on the main one.
  - Not a second renderer in `ade-draw`: it would need `usvg` beside the one GPUI brings, and without the fonts of the window it would warn about every word of every picture. Diagrams and charts are painted by Usta's own figures and cannot fail this way.
  - One kind of picture still passes `clean()` and is refused: a shape that multiplies itself through `use` outside `defs` (six levels of ten, or two levels of 55 over 700 shapes, both under the limits of 120 uses and 4,000 elements). The renderer stops at its limit of nodes. Nothing else could be crafted: characters XML forbids are already refused when the picture is read. The toolbox is tested with a stand-in verdict, the real renderer with these two pictures and with the one 0.14.0 kept.
  - In the chat a picture that cannot be rendered is one muted line, `This picture could not be drawn`, with `Details` beside it, which shows the reason as code. It is for pictures an older Usta kept and for what slips past the tool. Such a plate opens nothing large and has no menu. The plate is empty for a frame or two before the line comes, because the renderer answers off the main thread.
  - No live agent was asked in this round: no natural request makes an agent draw a shape that multiplies itself, so a run would prove the stand, not the agent.

## Design

- **A picture that could not be drawn.** One line in the muted tone of a caption where the picture would stand, the word `Details` as a quiet button beside it, and the reason below as a code block when it is open. No sign, no frame, no colour of an error: the chat stays calm, and the caption of the drawing stays under it.
