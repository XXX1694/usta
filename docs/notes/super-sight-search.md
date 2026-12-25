## Changelog

- The words of every conversation are indexed on this Mac, the archive too, so they can be searched. Keys and passwords never come into the index.

## Progress

- Schema 13: `heard_events` and the FTS5 table `heard_words` (without content: the index holds no text of its own), `sessions.heard`. `store/spoken/`: `told` (what of an event is heard, in English, Russian and Kazakh), `sought` (the typed words and their stems), `index`, `find`, `excerpt`.
- An event is heard in the transaction that keeps it. Talks from before schema 13 are read in the background by `storage/listens.rs`: a page of 100 events, 50 ms of rest, the newest talk first, nothing while Usta quits. `Store::hears_everything` says whether it is done.
- `Store::find_spoken(typed, most)` gives one place for each session: words of the talk before steps, then the newest.
- Letters are compared without case and without the dots of "ё"; the ending is cut in three languages, so "серверы" finds "сервере".
- Measured in release (`spoken_weight`, ignored tests). A real store of 10 MB: 2 183 events heard in 0.34 s, the slowest page 25 ms, a search 1 to 4 ms, the file grew by a tenth. A made up store of 100 000 events: 28 to 48 ms for a word that stands everywhere, under 4 ms for a rare one.

## Design

- Nothing on the screen yet.
