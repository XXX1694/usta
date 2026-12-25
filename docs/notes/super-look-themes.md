## Design system

- Six looks: Black (as before), Graphite, High contrast, Light, Kiiz, Dala. Each is one file in `crates/ade-ui/src/look/ready/`; `look::ready()` gives them, `look::follow(&prefs.look, cx)` puts on the one that is chosen. Settings, Look: Theme, or As in macOS with By day and By night.
- A look reaches what is open: `Look` is a global, lists forget their heights, terminals take the new palette (`Terminal::set_palette`).
- A terminal of a light look has a least contrast (`[terminal] least_contrast`): a colour that a program chose for a black ground is moved towards black until it reads. Black has none, so nothing is moved there. Lines and blocks that fill their cell keep their colour.
- Contrast is held for every ready look by the tests in `contrast.rs`: words, code on the page and on both bands of a diff, the signs of a diff, the terminal, words on an unlit phone. Amber is 3:1 on light grounds and 4.5:1 on dark ones: on light it is a dot and a line; a word in amber is `fill::waiting_word`.
- A word that a program puts on a filled row of the terminal, where it would be lost, is brought to 7:1.
- `USTA_LOOK=light` puts a look on in a driven debug build. `USTA_MEASURED_LOOK=light` does the same for the windows of the tests, for frame times: `USTA_MEASURED_LOOK=light cargo test -p ade-ui --release --test perf -- --ignored`.
- Dim text of a terminal steps back towards a light ground; on a dark one it is two thirds, as before.
- A picture that an agent drew wears the look: greys follow the ladder of its roles, turquoise, amber, red, green and the colours of charts become its own (`look/picture.rs`, `Picture::tinted`). A picture with any other colour stays as it was drawn, in a light look on a black plate. The same holds for the large view and for the saved file. Black repaints nothing.
- `[drawn] note` is the ink of words in such a picture; High contrast has white there. `[ink] at_rest` can be set by hand, the light looks do.
- Words on an unlit phone are light in every look (`fill::on_bezel`). Logos are repainted for light grounds in `look/logo.rs`.
- What gives way in a narrow panel: the folder of a file goes, the branch and the buttons under a phone take a second row.
- An unknown field inside `look` in settings.json is written back.

## Dependencies

- `objc2-app-kit`: the feature `NSAppearance`. "As in macOS" asks which of day and night the appearance is nearer to, because with Increase Contrast it has a name that GPUI does not know and takes for light.
