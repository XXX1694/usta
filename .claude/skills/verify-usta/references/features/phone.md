# A session on the phone

`Send to phone` links a session with the Claude app through Remote Control of Claude Code. Usta shows the link, says what is missing and closes a card that was answered elsewhere.

## Sub-features

- `phone-send`: sends a session to the phone after its turn.
- `phone-code`: a code to scan and a link to copy.
- `phone-lacks`: says what is missing: a plan, a sign-in, a newer Claude Code.
- `phone-race`: an answer on the phone closes the card here, and the other way round.
- `phone-denied-ran`: calls the person when a command ran although it was denied here.
- `phone-night`: the queue of the night can go to the phone too.
- `phone-disconnect`: disconnects after the turn. The palette offers it only while the session is on the phone.

## How to get to it (user POV)

- The sign of a phone in the head of a session, `Send to phone` in its menu and in the palette.
- `Settings` > `Claude Code` > `Questions only on the phone` and `Night queue on the phone`.

## Driving it with the driver

One picture: `scripts/play.sh feature phone`.

Preconditions:

- Scene `phones` shows devices, not this. There is no scene of a linked session; the tests `phone.rs`, `phone_night.rs` and `phone_leaves.rs` pretend one.

Steps:

- **Card.** In scene `chat`, `click id:session-phone`. The popover `id:phone-popover` says what is missing or offers `Send to phone`.

## Gotchas

- Nobody has tried it with a phone in the hand yet. Whether a question that Usta holds reaches the phone is known from the side of the Mac only.
- Usta types `/remote-control` into Claude Code. It waits for an empty line and never joins words that stand there.
