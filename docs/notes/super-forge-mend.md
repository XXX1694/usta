## Changelog
- Let Claude fix the checks of a pull request: a failed check goes to Claude with its log, up to three times, and you see which try it is. It stops by itself at the same error twice, and waits while you work in the session or your plan rests.

## Progress
- The host does it (`ade-host/src/queue/mends.rs`): it follows the PR with a keeper of its own, reads the logs of the failed checks, and types them through `Desk::delivers` with the key `repair:<PR>:<commit>`, so one commit is sent once, whatever happens in between. The rule is `ade_core::forge::Repair::next`, the memory `forge_watch` and `forge_repairs`.
- Only the names of the checks and their logs are sent. The title of the PR, comments, reviews and issues are neither read nor sent, a test holds both.
- `OwnWords::of_a_repair` is the fourth way Usta may begin a turn (`tests/all/ways.rs`).
- The window asks with `BusEvent::Mends` and hears `BusEvent::Mending`. Without a host the button is not there.
- Asked for again after it stopped by itself, it gets three new tries; a message that never arrived is looked for in the conversation before it is typed again. Once off, the host asks the server nothing more.
- A log the server does not give is asked for again after two minutes, or when its limit ends.
- A PR a window follows (`BusEvent::Forge`) is let through by the host now: before it was refused and every news of it stood in the journal as an error.

## Known issues
- While it is on, the window and the host each ask the server about the same PR.
- A commit the person pushes by hand does not pause it, a message does.
- While the last checks run and nobody works, the Mac may fall asleep: it goes on after waking.

## Design
- The question is the usual dialog and not the card inside the panel that Polina drew.
