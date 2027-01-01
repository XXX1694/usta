# super/bc-tongues

One test of the editor failed once on GitHub's Mac, in a run of 3426: `tongues::a_server_starts_only_when_the_person_allows_it_and_shows_mistakes` saw `["bad\n", "bad"]`. It was the program, and on the way a second fault of the same family was found in `ade-lsp`.

## Changelog

### Fixed

- The line under a mistake no longer grows under what is typed right behind it or right before it. Before, a line break typed behind a marked word put the words of the mistake beside the next line as well, and what was typed there was underlined too, until the language server answered again; with mistakes that only come on save that lasted until the next save.
- A mistake keeps its letters when a language server that both tells of mistakes by itself and is asked for them answers about a newer text. Before, the ones it had been asked for lay on the new text by their old line and letter until they were asked for again, a third of a second later at the earliest.

## Progress

- **The cause.** A mistake's place was carried over an edit by two rules that disagreed at its ends. `Mistakes::follow` (`ade-ui/src/editor/document/mistakes.rs`), for a key that comes after the answer, moved the end of a place with whatever was put in right at it. `Spans::carry` (`ade-files`), for an answer that comes after the key and was counted on the text before it, keeps a place before what was put in at it, except whole lines: a put-in text that ends with a line break pushes the place, which is right for the start of a line and wrong for the end of a word. The test typed `// bad` and a line break key by key; the pretended server answered for `// bad` while the line break was on its way, and the mark of that new `bad` took the line break in.
- **Which of the two it was on GitHub** cannot be read from the log, and does not matter: both orders give exactly `["bad\n", "bad"]`, and no other does. A place of one version laid on another text as it is would have given `["bad", "\nba"]`.
- **The repair.** A mistake never grows by what is put in at its ends: `not_grown` beside `carried` (a stop of a snippet still takes in what is typed at its end, that is its purpose), and `Spans::carry_range`, which carries the start of a stretch behind and its end before what was put in there. The other callers that build a range from two `carry` calls (sites of a contest, places of a search, the selection of vim) were not changed: each is another thing than a mistake and none of them failed.
- **Measured, without repeating a test and without load.** `editor_mistakes::a_mark_does_not_grow_by_what_is_typed_at_its_ends` hands the document the answer itself, before the keys or after them, for five things typed at the two ends of a marked word: 5 of 10 cases grown before (`"\n"`, `"\nx"` and `"s"` behind it with the answer first, `"\n"` behind it and `"y"` before it with the answer last), 0 of 10 after. `tongues::an_answer_for_the_text_before_the_last_key_lies_on_its_words` runs the whole way with a pretended server that is one change behind (mode `lags` of `ade-lsp/tests/all/pretend.rs`): `["bad\n", "bad"]` before, every time, `["bad", "bad"]` after.
- **The test that failed** asserted, right after the keys, a state that is only true until the next answer. It now types the line break first and the words after it, so that only the answer to the last text has two mistakes, and waits for those two. What it used to look at in passing is held by the two tests above.
- **The second fault, `ade-lsp`.** `Worker::tells_the_mistakes` laid every kept answer on the text of the answer that came last. A server that both pushes mistakes and is asked for them (the worker keeps the two apart as `pushed` and `pulled`) had the asked ones laid on the newer text as they were: `race_of_answers::what_was_asked_for_keeps_its_words_when_the_server_tells_of_a_newer_text` saw `["fine", "bad"]` for a file whose mistakes are `bad` and `wrong`, two lines having been put in above. Each kept answer now carries the text it was counted on (`worker/counted.rs`) and is brought to the text that is told by the same `carry_range`.
- **An answer older than every kept text is dropped.** The book keeps eight earlier texts of a file, one of a file over 1 MiB. `Page::text_of` gave the oldest kept text for a version older than all of them, so such an answer was laid on a text it was not counted on. It gives nothing now and the answer is not told: the marks a person has go on following the keys, and the server's answer for a newer text replaces them. A version that was never ours (below 1, or the current one and above) still means the text of now.
- The real rust-analyzer of this Mac walked `ade-lsp` `--test live rust_analyzer` once with the repaired worker: green in 4.5 s.

### Known issues

- **A server that gives no version and is late** is still laid on the text of now: nothing says which text it counted on.
- **A file that is not open** keeps what a server pushed about it as it came and lays it on the text that is opened later: only the disk knew the text. Unchanged.
- **The comparison of two texts is by lines, then narrowed from both ends.** When one line was changed at its start and broken behind a marked word between two answers, with no unchanged line between the two edits, the whole changed stretch is taken for the place of the mark. Not new; `ade-files` `Spans::between`.
- **`deeds::deeds_07_and_11_a_word_brings_its_import_and_a_symbol_is_found` waits a time, not the answer.** After `cmd-shift-o` it lets 600 ms of the test's clock pass and presses enter; when the list of the server has not come by then the palette keeps the enter for later (`command_palette/finder.rs`, `goes_when_told`) and the cursor is compared too early. Its twin `tongues::symbols_and_references_are_found_in_the_palette` waits for the palette to go. Not repaired here: another cause, and it has not failed.
- **`tongue_offers::nothing_is_offered_in_a_comment_or_after_escape` cannot fail at its last line.** It looks for offers right after the keys; a server that was wrongly asked would not have answered yet. It would need to wait for a later answer of the server and read its log. Not repaired here.

## Design

- A mark on a stretch of text does not grow by what is put in at its ends; a place without a length and a stop of a snippet go on as before.
- An answer of a language server is kept with the text it was counted on, and told in the places of another text only through the comparison of the two. Where the text is not known any more the answer is dropped, not guessed.
- A test that types while a pretended server answers names the moment: it hands over the answer itself (`has_mistakes`), or uses a pretended server that is slow in a known way (`lags`), or makes the last key the only one whose answer has what it waits for.
