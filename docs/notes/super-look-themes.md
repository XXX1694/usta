## Design system

- Six looks: Black (as before), Graphite, High contrast, Light, Kiiz, Dala. Each is one file in `crates/ade-ui/src/look/ready/`; `look::ready()` gives them, `look::follow(&prefs.look, cx)` puts on the one that is chosen. Settings, Look: Theme, or As in macOS with By day and By night.
- A look reaches what is open: `Look` is a global, lists forget their heights, terminals take the new palette (`Terminal::set_palette`).
- A terminal of a light look has a least contrast (`[terminal] least_contrast`): a colour that a program chose for a black ground is moved towards black until it reads. Black has none, so nothing is moved there. Lines and blocks that fill their cell keep their colour.
- Contrast is held for every ready look by the tests in `contrast.rs`. Amber is 3:1 on light grounds and 4.5:1 on dark ones: on light it is a dot and a line, not a word.
- `USTA_LOOK=light` puts a look on in a driven debug build. `USTA_MEASURED_LOOK=light` does the same for the windows of the tests, for frame times: `USTA_MEASURED_LOOK=light cargo test -p ade-ui --release --test perf -- --ignored`.
- Dim text of a terminal steps back towards a light ground; on a dark one it is two thirds, as before.
- A picture that an agent drew stands on a black plate in a light look, words on an unlit phone are light in every look (`fill::on_bezel`). Logos are repainted for light grounds in `look/logo.rs`.
- What gives way in a narrow panel: the folder of a file goes, the branch and the buttons under a phone take a second row.
- An unknown field inside `look` in settings.json is written back.

## Dependencies

- `objc2-app-kit`: the feature `NSAppearance`, for the menus and the buttons of the window to follow the look.
