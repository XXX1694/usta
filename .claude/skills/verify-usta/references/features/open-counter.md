# The open counter

Usta counts one thing, how many people use it, says so first and can be switched off. The numbers are open to everybody.

## Sub-features

- `count-day`: one download of a tiny public file on a day of use.
- `count-told`: nobody is counted before the line was on the screen.
- `count-off`: switched off it makes no request at all.
- `count-numbers`: leads to the open numbers.

## How to get to it (user POV)

- `Settings` > `Usta` > `Count me in the open counter`, and `How many of us`.

## Driving it with the driver

No picture: a build that Usta has not signed never counts and shows nothing of it.

Preconditions:

- A build that Usta has not signed never counts and shows nothing of it.

Steps:

- **Closest path.** `cargo test -p ade-ui --features driver --test all count::`.

## Gotchas

- No run of an agent may count as a person. `--smoke`, `--demo`, `--gallery` and `--data` never ask.
