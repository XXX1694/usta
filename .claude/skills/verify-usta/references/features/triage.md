# Through everything that waits

One key leads from one matter to the next, over all projects: requests, questions, what fell, changes to read, pull requests.

## Sub-features

- `triage-next`: opens the next matter and says `3 of 7` over the chat.
- `triage-later`: the same key or `Later` puts one off to the end.
- `triage-stop`: Escape stops; at the end the person is back where they were.
- `triage-safe`: a key that answered one card never answers the next.

## How to get to it (user POV)

- `cmd-shift-a`, `Session` > `Next That Needs You`, `Next that needs you` in the palette, the cell of the bar that says who waits.

## Driving it with the driver

One picture: `scripts/play.sh feature triage`.

Preconditions:

- Scene `home`, where more than one session waits.

Steps:

- **Begin.** `key cmd-shift-a`. The strip `id:triage` stands over the chat with a place and a sum.
- **Put off.** `click id:triage-later`. The next matter opens.
- **Stop.** `key escape` or `click id:triage-leave`. The strip goes.

## Gotchas

- One matter alone opens without a strip. Take a scene with two or more.
- It begins with what waits longest, not with the top row of Home.
- What waits on the phone is shown and answered nowhere but there.
