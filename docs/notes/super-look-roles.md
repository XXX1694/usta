## Progress

- Every colour of a view is a role now. A look is one TOML file (`crates/ade-ui/src/look/ready/black.toml`), read once into `Look` and worn through one door, `look::wear`, which dresses GPUI Kit from the same roles (`look/kit.rs`). `cx.look()` costs what `cx.theme()` costs: one lookup of a global.
- Black is what it was: every field of the kit's theme and every former constant is compared with its value before (`look::tests::black_is_what_it_was`), and 88 pictures (20 scenes, Settings, the palette, New session, Changes, the gallery at three sizes) are compared with those of the build before by a program. The tolerance named beforehand: a channel may be 1 of 255 off, more than that in at most 0.01 % of the points. Between two runs of the same build only the scene `board` and one row of live bars in the gallery (at most 0.033 % of the points) tremble.
- `settings.json` knows `look`, `text_size`, `density` and `tongue`. An unknown value costs only itself. Nothing in Settings shows them yet. `Prefs` is no longer `Copy`: `prefs::read(cx)` lends it, `prefs::current(cx)` gives a copy.

## Design

- Rule for a view: a colour is asked from `cx.look()`, `fill::*` or `cx.theme()`, a size and a length of motion are a token. The tests `roles::no_view_names_a_colour`, `no_view_names_a_size` and `no_view_names_a_curve` read the sources and name the line that breaks it.
- `fill::control`, `off`, `added`, `removed`, `bezel`, `finger` and `finger_edge` take `cx`. `code::source_text` and `code::text_color` take `cx`. `Sign::ink` takes `cx`.
- Turquoise has two roles: `theme.primary` (`accent.agent`) for words and the one solid button, `theme.ring` (`accent.mark`) for signs, rings, lines and progress. They are the same colour in dark looks and two colours in light ones, where a word needs 4.5:1 and a sign 3:1. A tick, a dot, a rule or an icon takes `ring`.
- The guards refuse any number inside `px(…)`, a share inside `opacity`, `alpha` and `mix`, a hex colour anywhere in a string, and the colours the kit thinks up by itself (`theme.blue`, `chart_1`). A length of time may stand only as a named constant of the files listed in `roles::CLOCKS`.
- New token files: `tokens/cursor.rs` (the agents' cursors), `tokens/folio.rs`, `tokens/reading.rs`, `tokens/waits.rs` (how long something stands or is left alone).
