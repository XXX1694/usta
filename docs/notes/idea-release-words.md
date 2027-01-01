## Changelog

- The page of a release on GitHub begins with what you get from it, in three to seven plain lines, and only then says how to install it. The same lines stand there in Russian and in Kazakh, each under its own fold.

## Progress

- **Б-74.** `scripts/release/whats-new.sh <version>` reads the part of `CHANGELOG.md` for the version: the sentence under its title, then the points before the first `###`, or the first points of `Added`, `Changed` and `Fixed` when there are none. Seven at most and 1,000 letters at most; `Known limits` are never shown as something new. `notes.sh` puts them above the steps of the installation, under the headline of the version in English, Russian and Kazakh.
- The English points are copied whole from `CHANGELOG.md`. What was not proven stands in the journal beside its point, so it reaches the page too.
- The owner's answer to "are they needed in Russian and Kazakh" was yes. `CHANGELOG.ru.md` and `CHANGELOG.kk.md` hold only these first points of a version, in the shape of the journal, and the page shows them folded (`По-русски`, `Қазақша`) below the list of GitHub. A tongue that says nothing about a version is left out and named on the error output. Whoever releases writes the points of the new version there: the test `release_words::the_journal_of_this_version_gives_three_to_seven_lines_without_inner_names` fails while one tongue has fewer points than the journal, or Kazakh points without a Kazakh letter.
- An Usta that is out reads the page of the next release with the reader it has: the first 4,000 letters, and of them the twelve lines after `## What's Changed`. So that list must begin where that reader still finds it whole: the page puts at most 1,900 letters above it, whatever the journals say, and the Russian and Kazakh points stand below it, written with `+`, which GitHub draws as the same list and that reader passes over. See `super-bc-drafts.md` for what holds it.
- A version the journal does not know leaves the page as it was and says so on the error output. A test reads the real journals for the version in `Cargo.toml`: three to seven points without names of crates or files.
- Releases that are out already keep their text. No release was made with it yet.
