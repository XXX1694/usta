## Changelog

- The row of a new version says what the version is good for, in a few words.

## Progress

- 2026-12-25. **Linux compiles for the Mac.** `compile.yml` runs clippy of the whole program for `aarch64-apple-darwin` on `ubuntu-latest` (`scripts/for-the-mac.sh` stands in for the C compiler and the Metal shaders, which clippy never links): 20 to 60 s, no queue for a Mac. A commit that begins `compile: ` is only compiled; any other also runs the tests of what it touches on the Macs. A release asks `scripts/green.sh` for a run in which lint, crates and window all passed.
- A version has a headline of at most 24 letters in English and Russian in `scripts/release/headlines.txt`; `notes.sh` puts it into the page of the release as a comment, and the row of an update shows it (`Offer::headlines_in`). A test asks for the headline of the version in `Cargo.toml`.
