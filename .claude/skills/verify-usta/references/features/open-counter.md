# The open counter

Usta counts one thing, how many people use it, says so first and can be switched off. The numbers are open to everybody.

## Sub-features

- `count-day`: one download of a tiny public file on a day of use.
- `count-told`: nobody is counted before the line was on the screen (Welcome, Home for people who already have sessions, or What is new).
- `count-version`: one download of a tiny file named for the release tag, once per version that is counted.
- `count-off`: switched off it makes no request at all.
- `count-numbers`: leads to the open numbers; the page says people counts are what the counter received, not an estimate of every open window. Beside them stand the stars of the repository by day: the number GitHub shows to everybody, read once an hour, with no name in it.

## How to get to it (user POV)

- `Settings` > `Usta` > `Count me in the open counter`, and `How many of us`.

## Driving it with the driver

No picture: a build that Usta has not signed never counts and shows nothing of it.

Preconditions:

- A build that Usta has not signed never counts and shows nothing of it.

Steps:

- **Closest path.** `cargo test -p ade-ui --features driver --test all count::`.
- **The page.** `python3 scripts/usage/test_page.py` draws it from invented numbers and holds what it says.

## Gotchas

- No run of an agent may count as a person. `--smoke`, `--demo`, `--gallery` and `--data` never ask.
- A person who already has sessions never sees Welcome; Home must still show the line once, or they stay uncounted.
- What Usta counts for the person alone, how often the large parts are opened, is in no request: see [only-on-this-mac](only-on-this-mac.md).
