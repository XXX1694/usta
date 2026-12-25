## Progress

- Every word a person reads comes from one catalogue, the crate `ade-words`: `words/<area>.toml` holds the languages side by side, `build.rs` turns each key into a Rust function. A missing key, a wrong parameter, a missing form of a number or a brace that does not match is a build error that names the file, the line and the key. No runtime dependency; a word without parameters is a `&'static str` and allocates nothing.
- English, Russian and Kazakh are known. Kazakh is offered only when it is whole (`Tongue::is_whole`); until then its missing words show the Russian ones and nobody can choose it.
- The language changes through one door, `tongue::speak`: the words, the kit's own words, the menu bar and the windows, without a restart. It is not offered to people yet (`tongue::IS_OFFERED`). To look at it, a build with the driver takes `USTA_TONGUE=ru`.
- Moved: Settings, the menu bar, the commands and the palette, the notes of a session, ages, durations, sizes, tokens, days and resets. What is not moved yet is listed in `words/not-words.txt`; the list can only become shorter (`outside::no_word_outside_the_catalogue`). A folder that is not in it takes its words from the catalogue from the first line, in every crate under `crates/`. A branch that was begun before the catalogue and brings a new file with words turns this test red after its merge: move the words, or name the place in the list while it is still old.

## Design

- A word is written `say::area::key()` with `use ade_words as say;`. A sentence with values: `with = ["name", "n: count"]`, then `say::area::key(name, n)`. A number beside a noun is `count` and has its forms: `one`, `other` in English, `one`, `few`, `many` in Russian. One sentence holds one number.
- Never build a sentence from pieces and never inflect what is put in: "в проекте {name}", not "в {name}е".
- The Russian voice: the agent is "он" and has verbs ("Читает split.rs"), a button is an infinitive ("Разрешить"), a place is a noun ("Правки"), "вы" is small, no "пожалуйста", no "успешно", no exclamation mark. `voice::the_voice_holds` keeps it for every key.
- An `ElementId` never comes from a shown word: `page::setting` takes the word as a function and names the row by its English text.
