# Look and language

Six themes, own ones, an accent, a font, a density, a size of the text and three languages. Everything changes at once.

## Sub-features

- `look-theme`: Black, Graphite, High contrast, Light, Kiiz, Dala.
- `look-day-night`: one by day and one by night, as in macOS.
- `look-own`: a theme of one's own as a small file.
- `look-accent`: the colour of the agent and of the main button.
- `look-font`: the font of the window.
- `look-density`: tight, usual, roomy.
- `look-size`: 90 to 130 % of the text.
- `look-tongue`: English, Russian and, from 0.7.0, Kazakh.

## How to get to it (user POV)

- `Settings` > `Look`. `cmd-+`, `cmd--`, `cmd-0` for the size.

## Driving it with the driver

One picture: `scripts/feature.sh look`.

Preconditions:

- Any scene. `USTA_LOOK`, `USTA_TONGUE`, `USTA_TEXT` and `USTA_DENSITY` put one on from the start.

Steps:

- **Every look.** `LOOKS="black light kiiz" scripts/shots.sh <program> <folder>` takes the same scenes in each.
- **Size.** `key cmd-+` twice. Nothing is cut and no row lies on another.

## Gotchas

- The terminal keeps a size of its own.
- Claude Code and the programs keep the language they speak.
- Kazakh words were not proofread yet.
