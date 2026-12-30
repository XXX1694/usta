# super/issues-2-c

## Changelog

- **Settings are islands.** A list of the chapters stands at the left, each chapter is an island of its own, and a click or Enter brings one to the top. ⌘F and a few words leave only the settings that say them, shortcuts included.


## Progress

- Б-90: every setting that was there is there, in the order it had. `Chapter` names the twelve chapters once (`settings/chapters.rs`); each answers with an `Isle` of `Line`s, and a `Line` knows the words it says, so the search reads the same names and explanations the person reads, in the language of the window, and no second list can drift from the page. The chapter "Model" of the small local jobs is called "Local model": alone in a list "Model" said nothing. The page keeps one scroll, so everything that led to Usage or to Usta leads there as before. The room of the page is never under 864, so there is no narrow form: at 880 the rows beside the list are 644 wide. Tests: `settings_islands`, `settings_usage`.

## Design

- Settings lie on the glass of the window like Home: the list of chapters is a card of 216 that is as high as its rows, the chapters are cards of at most 720, the gap of the window between them. The chosen row of the list has the plate and the bright ink of the sidebar's rows. A chapter names itself in quiet ink at its top, without a rule. There is no running head: the list says where the page stands.
