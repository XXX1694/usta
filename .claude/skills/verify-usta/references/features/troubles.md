# When something goes wrong

A used up limit, a lost network, an expired sign-in, a crash: the chat says what happened in plain words, with one button that helps. Usta notices by itself when it is over.

## Sub-features

- `trouble-limit`: a used up limit with the time it resets, then `Continue`.
- `trouble-network`: no connection, noticed when it is back.
- `trouble-sign-in`: an expired sign-in goes on after signing in.
- `trouble-crash`: a crash keeps the conversation.
- `trouble-silent`: says when nothing was heard for long.
- `trouble-circle`: tells the person and the agent that it goes round in circles.
- `trouble-stand-in`: an overloaded model gives way to the next one.
- `trouble-facts`: after compaction the agent gets the facts Usta knows for certain.
- `trouble-kept`: a session that was cut off waits under `Needs you`.

## How to get to it (user POV)

- It comes by itself as a notice over the message box, and as `Needs you` on Home.

## Driving it with the driver

No picture: no stand-in `claude` of a picture ends with a trouble; the tests of `ade-ui` do.

Preconditions:

- A stand-in `claude` that ends with the trouble, see `crates/ade-ui/tests/support`. No scene of the demo holds one: the demo never fails.

Steps:

- **Closest path.** `cargo test -p ade-ui --features driver --test all failures::` drives the same window with stand-ins.

## Gotchas

- Each cause has its own words and one button. A notice with the raw text of Claude Code means an unknown cause: report it.
- `Continue` of the button is an event in the chat, the word typed by a person is a message.
