## Changelog

- Settings, Look, Accent: the colour of the agent and of the main button. The one of the theme or seven more, each reads in every theme.
- Settings, Look, Font: as in the theme, the system one, New York, a monospaced one and those of Helvetica Neue, PT Sans, Georgia and Charter that stand on this Mac. A font this Mac lacks gives way to the system one, and the row says so.
- Themes of your own. A theme is a small text file: a name, a theme to start from and what differs, colours, accent, fonts, density. Settings add it, save the one you wear and show what is wrong with a broken one, the last look stays.

## Progress

- `look/shade.rs` counts in OKLCH and moves an ink away from its ground until it reads. `look/pairs.rs` holds the least contrasts, the tests read the same numbers. `look/accent.rs` dyes a look with an accent. A colour closer than 25° to amber or red is refused, it means something else.
- `look/own.rs` reads a theme file, `look/write.rs` writes one, `look/shelf.rs` keeps `themes/*.toml` beside `settings.json`. Files are read at start and each time the window comes to the front. The id of such a theme is `own:<file>`.
- `look/font.rs`: a font is kept by a plain name (`system`, `New York`, `monospaced` or a family). macOS has no family called New York, it is `.AppleSystemUIFontSerif`. Avenir Next and Trebuchet MS are not offered, they lack the Kazakh letters.
- Unlike the paper, there is no `.last.toml`: a theme that broke while Usta was closed starts from black, or from the light one of the day.

## Design

- Settings, Look: "Theme" lists the ready themes and then your own, under it "Themes of your own" with "Save as file…" and "Add theme…", then "Accent".
