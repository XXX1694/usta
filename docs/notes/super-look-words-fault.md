## Design system

- The words of `fault/` come from the catalogue (`words/fault.toml`, `common.toml`, `count.toml`), English and Russian. A fault keeps the way to say its headline and advice (`fault::Phrase`), not the text, so it follows a change of language. `Fault::new(name, sign, headline, advice)` takes a function of the catalogue without its brackets, `say::fault::xcode_is_not_on`, or a closure where the sentence has values: `move || say::fault::line_of_settings(line)`.
- `Fault::headline()` and `advice()` give a `String`.
- What the button asks of the agent stays English and lives in `fault/git/asks.rs`, the report for GitHub too.
- The rules of a fault (a headline of 48 letters at most, an advice of 90) are held in both languages by `fault::rules::hold_for`.
