## Changelog

- Home and the Team tab no longer offer Allow for a command Usta cannot read to its end (`$(…)`, backquotes, `<<`): it is read in the chat.
- Search in conversations leaves out more keys: those inside an address (Slack, Telegram), between slashes (AWS), and passwords named in Russian and Kazakh.
- The words of a deleted conversation leave the search file too, in the background.
- A chat opened from Home can be written to at once.
- A session cut short by a quit shows when it was last heard, not when Usta started.

## Progress

- `Wish::may_be_allowed_beside_the_chat` is the one rule for Allow outside the chat: the command was read (`is_unread`) and nothing in it is final.
- `veil/secrets.rs`: `hides_a_key` looks at one part of an address or a path, `is_a_key_with_slashes` at a whole word, `length_of_a_phrase` knows names of two words. A search no longer cuts a line at 4 KB.
- `store/spoken/forget.rs`: FTS5 keeps the words of a deleted row until its segments are merged. `Store::deletions` wakes `storage/listens.rs`, which merges 64 pages at a time; what a quit left behind is merged after the next start. Pages the merge frees keep their bytes until they are used again or the file is packed.
- Older talks are read at most 100 events or 256 KB at a time.
- The keyboard of Home is `Cockpit::page_focus`; a chat that opens takes it over.
