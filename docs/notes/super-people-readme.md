## Changelog

- The page of the repository says in half a minute what Usta is, in English, Russian and Kazakh.

## Progress

- R-05. `README.md`, `README.ru.md` and `README.kk.md` have the same headings, points and links: `ade-words`, `tests/all/readme.rs` holds them together. The tables of keys and crates moved to `docs/KEYS.md` and `docs/CRATES.md`.
- "What leaves your Mac" names every connection Usta opens by itself: GitHub once a day for a new version, and an empty one to `api.anthropic.com` to see whether Claude can be reached (`ade_bridge::reaches_claude`). Whoever adds another one adds it there, in three languages.
- Three films of the demo, `docs/screens/{answer,team,phone}.gif`, 7 to 10 seconds each, stand where the stills stood. They were taken by the driver on a Mac of GitHub from the demo itself (12 frames a second, 1440 × 900), nothing in them is real. 0.35 s were cut from `team.gif`: a helper was called by its raw role there, which is fixed.
- The live demo stamps its steps with the time they are shown at (`Teller::wake`). Before that a step could begin after the report of its helper, and the helper stood as stopped at the end.
- The Kazakh text waits for a reader whose language it is.
