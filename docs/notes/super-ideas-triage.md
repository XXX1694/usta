## Changelog

- ⌘⇧A goes through everything that waits for you, one after another: requests, questions, what fell, changes to read, pull requests. "3 of 7" stands above the chat, the same key puts one off, Escape stops, and at the end you are back where you were.

## Progress

- 2026-12-26. **One pass over all that waits** (`ade-ui/src/triage`, door `Part::Triage`). No new page and no new key: ⌘⇧A, the counter "N need you" and the menu lead into it, each matter is answered where it always is (the card, the notice, Changes), so a request that cannot be undone asks for the same attention as in the chat. One alone is opened as before, without the strip.
- The model is `triage/run.rs`, without GPUI: requests, questions, falls, changes, PRs, within a kind the longest waiting first, what is in sight first among its kind. What is new comes last. A card that somebody answered in the terminal leaves the count, what is no card counts as decided once it is gone, a lost answer comes back at the end.
- **A key that answered one card never answers the next** (`triage/hands.rs`): while Enter is held, its repeats reach nobody, and neither does a press within 300 ms after the next one came. A key-up that nobody heard is over after 2 s. The same holds for Space and the digits.
- **Nobody is led away who writes**: while words that were typed at this matter stand in a field, or a key went into a field or a terminal within the last 2 s, the pass waits, also when the agent went on by itself. An old draft does not hold it.
- Within a kind the longest waiting comes first, also among the cards of one session: until now ⌘⇧A began with the newest one and went round in a circle.
- The side panel opens for changes and pull requests and is afterwards as it was. Going to another session or page by hand ends the pass without a word.

## Design

- **The strip of a pass** stands under the head of the chat: `ROW_LG`, "3 of 7" in `type_meta`, segments of `home::SEGMENT` up to ten matters (behind in `fill::idle`, here in `foreground`, to come in the hairline's colour), "Later" with its key and a cross. No colour: amber stays with the card, turquoise with its button.
- The end is one toast: "5 decided. 2 put off."
- The keyboard always lands on what is read first (the request, the diff, the sheet of the PR), never on a button that sends something; only the one button of a notice takes it, because it repairs.
