# super/bc-chat

Two ideas of the backlog: the message of a commit says what was done (issue 139), and the night of the queue can be copied as a picture (issue 150).

## Changelog

### Added

- On the morning Home the dots of the night have `Copy picture`: a picture for a post, with how many tasks are done, how many passed their checks, how long the agents worked, the mark of Usta and the address of the download. No project, task, branch, path or name is on it, and Usta sends it nowhere. `Copy the night as a picture` in the palette does the same.

### Changed

- The message Usta suggests for a commit says what was done: the first sentence the agent said after its edits, in the language it wrote it. Before, it was your request. Without such a sentence, when the agent ended with a question, or when you changed the files by hand, it is the request as before. A local model that you switched on still words the commit first, and what you write in the field always goes instead.
- `Add the request` puts your request under such a message, also a request of one line.

## Progress

- **Which words name a commit** (`ade-ui/src/cockpit/git/subject.rs`, `subject/described.rs`). Three sources in this order: the draft of the local model when it is on (`Cockpit::commit_draft`, unchanged), the agent's own words, the task. The agent's words are the last text that follows the last edit of a turn: a text before the edit is an intention, not a result, so it does not count. A prompt that names no task (`yes`, a slash command) stays part of the turn before it, as it did for the edits, and a text after it that follows no edit does not describe.
- **Several turns with edits before one commit: the first one describes it.** The same turn already named the commit by its request, so the line and the request under it always belong together. The other choice, the last turn, would name a commit after its last correction.
- **What is taken of the answer.** The first sentence that tells something: a question, a line that ends with a colon, a heading, a table, a code block and a greeting or a lone `Done.`, `Готово.`, `Дайын.` are passed over; marks of lists, bold, code and links are left out; it is cut between words at 72 letters by the function that already cut the request. A sentence ends at `.`, `!`, `?` or `…` before a space, unless a small letter follows (`e.g. the cart`). A word that says nothing before a comma, a colon or a dash is dropped (`Done — the cart counts once`), and the rest keeps its own first letter: making it a capital would spoil a name of the code.
- **The same care as for a request.** A sentence that `stays_here` refuses (a key, an address, a path) describes no commit and the request is tried. A name with two dots that is no file of the commit, `vite.config.ts` of another project, reads as an address, as it does in a request.
- **A request under a description** is offered whole, also when it is one line: the line above no longer repeats it. Under a line that is the request itself nothing changed.
- **Not done:** the third source of the issue, Claude itself at a press. It would send words to an agent that the person did not write, and the list of what Usta sends (`ade-host/tests/all/ways.rs`) would have to grow for it.
- **The picture of the night** (`ade-draw/src/card.rs`, `ade-ui/src/home/night/picture.rs`). The card is an SVG written by `ade-draw` and turned into a PNG by the function that copies a drawing of the chat (`drawing::export::png`), off the main thread. No new dependency.
- **One fixed look, the black page.** The inks are read from the black look (`look::usual()`), whatever look the window wears: a picture in a feed is known by one face, and one picture can be checked dot by dot. 640 × 360, drawn at twice that, 1280 × 720; every place on the card is a whole dot at that size (`ade-draw` `card::the_card_has_one_size_and_stands_on_whole_dots_at_twice_its_size`).
- **Nothing private can reach it by its type.** The card is built from `picture::Numbers`, five numbers and nothing else, and from words of `ade-words`. `home::tests::picture::nothing_of_a_project_a_task_or_a_person_reaches_the_picture` reads the text of the picture in three languages and finds exactly those words.
- **Which numbers.** The tasks the summary tells (`summary::over`), so the text and the picture of one menu agree: done and all as in the sentence of Home, checked as there, and the time is the sum of what the rows of the ladder say one by one, for the tasks that ended. A time nobody measured is left out. No picture when no task was done.
- **The address** is `github.com/XXX1694/usta/releases/latest`, made from the `repository` of `Cargo.toml`.
- **A figure** shows its numbers large and what stands beside them small (`5 h 12 min`), and the whole after a slash small too (`12 / 14`). The columns are laid by their content: as wide as the text is guessed to be (`ade_draw::ruler::Guess`, six tenths of the size for a large digit), 24 to 56 apart, and a row that does not fit is drawn smaller in steps, all counts alike. Looked at in three languages with 12 of 14 tasks and 5 h 12 min, and with 128 of 130 and 23 h 59 min: nothing touches and nothing leaves the edge. `ade-draw` cannot measure a font, so the rule is held on guessed widths (`card::the_columns_keep_apart_and_a_long_night_is_drawn_smaller`) and by the eye on the pictures.
- **What a machine without the fonts of macOS proves.** The tests of the picture look at its size, its page and the mark, not at letters, so they pass on Linux too and are not in `scripts/window-only-on-the-mac.txt`. The clipboard of a test is the pretended one.
- **A key in the task.** A task that holds a key, an address or a path names no commit, as before. When the agent's sentence is clean, it now names the commit and the request is not offered under it (`commit_described::a_task_with_a_key_is_named_by_what_was_done_and_stays_out_of_the_commit`).
- **A file of the commit may be named.** A word of the sentence that is the path or the name of a file changed in this very commit does not count as a path that must stay here: it is in the commit anyway. Every other path still sends the line back to the request.
- **Words new** (en, ru, kk; the Kazakh is written by the agent, not read by a speaker: Б-12): `home::copy_picture`, `home::picture_copied`, `home::no_picture`, `home::picture_was_not_copied`, `night::card_night`, `night::card_queue`, `night::card_done`, `night::card_checked`, `night::card_worked`, `commands::copy_the_night_picture`, `commands::copy_the_night_picture_also`.

## Design

- **The card of the night** (`ade-draw::card`): a black page 640 × 360 with an edge of 48, the inks of the black look. Top left the mark in the accent, 32, and `Usta` at 22, weight 600; top right the title in the quiet ink at 16. Up to three counts in a row from the left edge: a number at 60, weight 600, in the text ink; what stands beside a number, and the whole after a slash, at 22 in the quiet ink; under it a line at 15 in the quiet ink. A row that is too long is drawn at 54, 48, 42 or 36, all counts alike. A hairline at 300 and the address at 14 in the quiet ink. Nothing else: no gradient, no glow, no frame, one accent.
