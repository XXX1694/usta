## Changelog

- The page of a release on GitHub begins with what you get from it, in three to seven plain lines, and only then says how to install it.

## Progress

- **Б-74.** `scripts/release/whats-new.sh <version>` reads the part of `CHANGELOG.md` for the version: the sentence under its title, then the points before the first `###`, or the first points of `Added`, `Changed` and `Fixed` when there are none. Seven at most; `Known limits` are never shown as something new. `notes.sh` puts them above the steps of the installation, under the headline of the version in English, Russian and Kazakh.
- The points are copied whole and in English, as the journal is only in English. What was not proven stands in the journal beside its point, so it reaches the page too.
- A version the journal does not know leaves the page as it was and says so on the error output. A test reads the real journal for the version in `Cargo.toml`: three to seven points without names of crates or files.
- Releases that are out already keep their text. No release was made with it yet.
