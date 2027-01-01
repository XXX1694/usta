# The sign in the menu bar

With the window closed, a sign in the menu bar of macOS says how many agents work and who waits, opens Usta on the one who waits, and takes an answer where Home would take it. It is off until the person switches it on.

## Sub-features

- `bar-sign`: the sign stands only while no window of Usta is open and an agent works or waits. It is the mark of Usta, with the number of those who wait for the person beside it. A task of the queue counts as work from its start to its check, so the sign stays through a night. A window that opens, or the last agent coming to rest, takes it away.
- `bar-menu`: the menu says how many work, then every session that waits with the words its card has on Home: what the request wants, or the last phrase of the question. Six are named, the rest is counted. A session that only waits for its limit is named with the hour and not counted.
- `bar-open`: a press on a session opens Usta on that session; `Open Usta` and a click on Usta in the Dock open it on Home.
- `bar-answer`: `Allow` and `Deny` stand under a request that Home would let one grant and that is read whole in at most three lines, with what it leads to; the answers of a question stand under it. Everything else is only opened.
- `bar-guard`: the sign can say one thing to the host, a plain answer to a card it was shown. It starts no terminal, types nothing, stops nothing and changes no mode.
- `bar-off`: `Sign in the menu bar` under `Settings` > `System`, off until the person turns it on. Who never touched the switch has chosen nothing: the setting is kept empty, so another usual value would reach them later.

## How to get to it (user POV)

- First switch it on: `Settings` > `System` > `Sign in the menu bar`, `id:settings-menu-bar`. It is off in a fresh Usta.
- Then leave agents at work and close the window: `cmd-q`, then `Leave them working`. Or let the queue run with the window closed.

## Driving it with the driver

No picture: the driver draws the window, and the sign lives in the menu bar of macOS.

Preconditions:

- None for the words: `ade-ui --menu-bar unseen --data <file>` is the same program without a sign. It reads what a host would say from its standard input and prints every menu it would show to its standard error.

Steps:

- **The words of every state.** `cargo test -p ade-ui --test all menu_bar::`.
- **The menu as AppKit lays it out, and a press through its target.** `cargo test -p ade-ui --test all menu_bar_unseen::`, on a Mac.
- **The host: when it lights, what it takes, when it goes out.** `cargo test -p ade-host --test all lamp::`.
- **The switch.** Scene `home`, `key cmd-,`, `click id:settings-to-system`, `click id:settings-menu-bar`.

## Gotchas

- Nobody has looked at the sign itself yet: no test may put one into the menu bar of the person. How it looks, where macOS places it and whether the new window comes to the front are for the eyes of a person.
- To macOS the sign is Usta, running without a window. A click on Usta in the Dock therefore reaches the sign, and the sign opens the window.
- A menu that is open does not change. What came meanwhile stands there when it is opened again, and a press on what is answered already is refused by the host.
- The sign is a program of its own that the host starts and ends. If it falls, the host tries it three times and then waits until a window was open or nobody worked; agents and the queue never wait for it.
- A window started by a test, by the driver or with `--smoke` never asks the host for a sign.
- On a Mac that was logged out while the host lived on, the sign may not come: it needs the screen of the person who is logged in.
