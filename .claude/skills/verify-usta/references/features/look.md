# Look and language

Six themes, own ones, the ones other people made, an accent, a font, a density, a size of the text, glass and three languages. Everything changes at once.

## Sub-features

- `look-theme`: Black, Graphite, High contrast, Light, Kiiz, Dala.
- `look-day-night`: `Theme as in macOS`, the first row of the chapter: one theme while macOS is light and one while it is dark.
- `look-own`: a theme of one's own as a small file: colours, and when the file names them a font and a density. The font of the window that a theme names is worn while `Font` says `As in the theme`, its font of code always, and its density is set when the theme is added or chosen in the list; the font of the window and the density can be changed in Settings afterwards. `Save as file…` writes the look that is worn with its font and the density of the moment.
- `look-gallery`: `Community themes` leads to the folder `themes` of the repository: the themes people sent, a picture of each and the rules for sending one. A theme from there is worn as any file, with `Add theme…`. It brings colours only: whoever adds one keeps their density and their font, and the check of the folder refuses a file that names either.
- `look-accent`: the colour of the agent and of the main button.
- `look-font`: the font of the window.
- `look-density`: tight, usual, roomy.
- `look-glass`: the desktop through the window: clear, tinted or off. Reduce transparency of macOS and a full screen switch it off, Increase contrast makes the islands firm.
- `look-sessions`: every session has one of six colours and a sign of nine dots beside its name in the list, on Home, in the search and in the head of its chat; the mark of its state stands after the name. A session that begins is given a colour and dots that no living session wears (with six colours taken, the one taken longest ago), and keeps them after a restart. A session from before 0.12.0 wears what its id gives, so two of those may look alike. The sign wears its colour as written, on glass too; the colours keep away from the amber of a question, the red of a failure and the green of what passed. What the agent does now, the line of work and the step under way are in the colour of the session. The dots run only in the head of an open session that works, and stand still with Reduce motion.
- `look-pills`: a state said in a word lies in a flat pale pill: `Waits 3m` on Home, and in the head of a session, when neither the list nor the bar is there to say it, `Working` in the colour of the session, `Needs you`, `Ready`, `Failed`.
- `look-warm`: what waits for the person lies on one even sheet with a little amber in it: on Home the open question and every other session that waits, in a session the card that waits, and the island of the message box while a question stands on it. Nothing glows. Without glass (Reduce transparency, Increase contrast, a full screen, glass off) the sheet is plain and the open question, or the card of a session, has a thin amber line; the other sessions that wait have none.
- `look-size`: 90 to 130 % of the text.
- `look-tongue`: English, Russian and, from 0.7.0, Kazakh.

## How to get to it (user POV)

- `Settings` > `Look`. `cmd-+`, `cmd--`, `cmd-0` for the size.
- `Settings` > `Look` > `Community themes` (`id:settings-community-themes`) opens the folder in the browser.

## Driving it with the driver

One picture: `scripts/play.sh feature look`.

Preconditions:

- Any scene. `USTA_LOOK`, `USTA_TONGUE`, `USTA_TEXT` and `USTA_DENSITY` put one on from the start.
- Glass: `USTA_DESK=white|black|picture` is what lies behind the window in a picture (`picture` when nothing is said), `USTA_GLASS=clear|tinted|off` is the stop, `USTA_TRANSPARENCY=reduced` and `USTA_CONTRAST=more` stand for the two settings of macOS.

Steps:

- **Every look.** `LOOKS="black light kiiz" scripts/shots.sh <program> <folder>` takes the same scenes in each.
- **A theme from a file.** `USTA_LOOK=themes/qongyr.toml` wears that file from the start, in any scene. A file that Usta refuses ends the run with the reason, before a window is drawn.
- **The gallery.** `scripts/themes.sh` takes the picture of every file of `themes` into `themes/previews` and writes the list at the end of `themes/README.md`.
- **Size.** `key cmd-+` twice. Nothing is cut and no row lies on another.
- **Glass.** The same scene with `USTA_DESK=white` and with `USTA_DESK=black`: the field between the islands takes the tone of the desk, the islands stay what they are, text and quiet text read at 4.5 to 1 on every sheet and on every plate of the strip and of the list of projects; idle text at 4.5 on a sheet and under the pointer, at 3 under a choice; a coloured mark at 3 on a plate; and the two pale inks of what is off or at rest no worse than on the page. The chosen row of the sidebar lies on a plate a little lighter than its sheet over every desk, the row under the pointer on a fainter one. With `USTA_GLASS=off` or `USTA_TRANSPARENCY=reduced` the field is plain.
- **Sessions and what waits.** Scene `home`: every island begins with the dots of its session, in the list and on Home in the same colour, and the living sessions all differ; two islands are warm, evenly, and nothing shines. Scene `question` or `permission`: the card is warm. Scene `chat`: nothing is. The same with `USTA_TRANSPARENCY=reduced` or `USTA_CONTRAST=more`: plain sheets, an amber hairline around the open question only. A session of the demo has the same colour at every start.

## Gotchas

- The terminal keeps a size of its own.
- Claude Code and the programs keep the language they speak.
- Kazakh words were not proofread yet.
- A picture and a film show glass over a stand-in desk that Usta paints itself. The blur of macOS is behind a real window only, and no picture of the driver has it.
- The two settings of macOS are read when Usta starts and when its window comes to the front again.
- A theme of the gallery is held to the rules of the six by the tests, `cargo test -p ade-ui --lib look::`, `contrast::` and `session_sign::`. Whether it is calm and new is judged by whoever merges it.
- The check reads the folder `themes` as git holds it. A file that git ignores is not seen, one that git would take is.
- A driven run opens no page: the link is proven by the address it asks for.
