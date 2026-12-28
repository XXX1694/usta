# Look and language

Six themes, own ones, an accent, a font, a density, a size of the text, glass and three languages. Everything changes at once.

## Sub-features

- `look-theme`: Black, Graphite, High contrast, Light, Kiiz, Dala.
- `look-day-night`: one by day and one by night, as in macOS.
- `look-own`: a theme of one's own as a small file.
- `look-accent`: the colour of the agent and of the main button.
- `look-font`: the font of the window.
- `look-density`: tight, usual, roomy.
- `look-glass`: the desktop through the window: clear, tinted or off. Reduce transparency of macOS and a full screen switch it off, Increase contrast makes the islands firm.
- `look-sessions`: every session has one of six colours and a sign of nine dots, both from its id, beside its name in the list, on Home, in the search and in the head of its chat. The mark of its state stands after the name. The colours keep away from the amber of a question, the red of a failure and the green of what passed. Two sessions may wear the same colour; their dots differ. The dots run only in the head of an open session that works, and stand still with Reduce motion.
- `look-pills`: a state said in a word lies in a flat pale pill in the ink of its word: `Waits 3m` on Home, and in the head of a session, when neither the list nor the bar is there to say it, `Working` in the colour of the session, `Needs you`, `Ready`, `Failed`.
- `look-light`: one matte amber light under what waits for the person, seen through its glass: on Home under the open question and under every other session that waits, in a session under the card that waits. Nothing else glows. Without glass (Reduce transparency, Increase contrast, a full screen, glass off) there is no light and what waits has an amber hairline.
- `look-size`: 90 to 130 % of the text.
- `look-tongue`: English, Russian and, from 0.7.0, Kazakh.

## How to get to it (user POV)

- `Settings` > `Look`. `cmd-+`, `cmd--`, `cmd-0` for the size.

## Driving it with the driver

One picture: `scripts/feature.sh look`.

Preconditions:

- Any scene. `USTA_LOOK`, `USTA_TONGUE`, `USTA_TEXT` and `USTA_DENSITY` put one on from the start.
- Glass: `USTA_DESK=white|black|picture` is what lies behind the window in a picture (`picture` when nothing is said), `USTA_GLASS=clear|tinted|off` is the stop, `USTA_TRANSPARENCY=reduced` and `USTA_CONTRAST=more` stand for the two settings of macOS.

Steps:

- **Every look.** `LOOKS="black light kiiz" scripts/shots.sh <program> <folder>` takes the same scenes in each.
- **Size.** `key cmd-+` twice. Nothing is cut and no row lies on another.
- **Glass.** The same scene with `USTA_DESK=white` and with `USTA_DESK=black`: the field between the islands takes the tone of the desk, the islands stay what they are, text and quiet text read at 4.5 to 1 on every sheet and on every plate of the sidebar; idle text at 4.5 on a sheet and under the pointer, at 3 under a choice; a coloured mark at 3 on a plate; and the two pale inks of what is off or at rest no worse than on the page. The chosen row of the sidebar lies on a plate a little lighter than its sheet over every desk, the row under the pointer on a fainter one. With `USTA_GLASS=off` or `USTA_TRANSPARENCY=reduced` the field is plain.
- **Sessions and the light.** Scene `home`: every row begins with the dots of its session, in the list and on Home in the same colour; two islands wait and each has one light in its lower half, none elsewhere; count them. Scene `question` or `permission`: one light, under the card. Scene `chat`: none. The same with `USTA_TRANSPARENCY=reduced` or `USTA_CONTRAST=more`: no light, an amber hairline around what waits. The demo makes new ids at each start, so a session's colour differs from picture to picture.

## Gotchas

- The terminal keeps a size of its own.
- Claude Code and the programs keep the language they speak.
- Kazakh words were not proofread yet.
- A picture and a film show glass over a stand-in desk that Usta paints itself. The blur of macOS is behind a real window only, and no picture of the driver has it.
- The two settings of macOS are read when Usta starts and when its window comes to the front again.
