## Changelog
- The phone in the preview stays large in a low window and with large text: the steps of the check give way to it, down to one line that opens and closes.
- The cursor of an agent and the steps under the phone speak the language of the window, also for swipes, hidden passwords and the result of a check.
- A deed on one of several devices names the device in Russian and Kazakh too.
- A step that did not find its button says apart what it looked for and what is on the screen.
- The cost of compared variants is named as what it is, an estimate at API prices.
- Under a phone stands the name of the role that drives it, where there is room.
- The report of the device board keeps its title in one line, and the rule at the edge of its table is whole.

## Design
- The screen in the preview keeps `phone::LEAST` of height; what stands under it takes the rest (`panel/verification.rs`). "Low" is the height of the window divided by the size of the text.
- What an agent does reaches the window as a deed and a name, and the device as a part of its own (`deeds::Named`): `named` stays the whole English name for an Usta that is older, `on` is added beside it. Between host and window the question `names` carries `apart`, and only who asks for it gets the two parts.
- The rule at the edge of a grid that scrolls sideways is drawn once over the whole table (`lanes::cuts`), never row by row.
