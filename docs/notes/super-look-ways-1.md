## Changelog

### Fixed

- Settings: the switch about questions on the phone says what it does when it is on, "Questions only on the phone".
- When the message that broke a check is found, the button says where it leads: back to before it broke.
- A rule that is too long is told beside its whole field: the field comes into sight, and its first and last lines are never cut in half.
- Knowledge: the sentence about what Claude reads goes to a second line instead of leaving the window.
- The faint code beside an empty chat ends before the question, and in a small window it is not there.

## Design

- `folio::lines` keeps the air of a field outside of its text, so a text that scrolls shows whole lines only. The form of a rule comes to rest on a whole line after the wheel.
- The form of a rule is brought into sight when it opens, while it is written and when something is wrong with it (`session/rule/sight.rs`): whole when it fits, else its beginning.
- `field::beside_nothing` ends `sheet::GAP` before the text; less than `field::LEAST` is no zone at all.
