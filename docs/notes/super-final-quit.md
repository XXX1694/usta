## Changelog

- Quitting asks about an unsaved `.env` also while agents go on without the window: first the file, then the agents. Before, the last changes were lost without a word.
- An update asks before it stops agents that work while the history of your chats is still closed.
- (With 0.10.0, behind `closed::Part::Acp`.) A restart for an update and logging out of the Mac see an agent without a terminal, such as Gemini CLI, and ask before they stop it. At rest it is no longer called a terminal that still runs when you quit.

## Progress

- 2026-12-26. **What a leaving window counts** moved to `quit/holding.rs`. A session counts when a terminal runs in it or when a guest is active in it (`Cockpit::has_a_guest`, not `has_agent`: the stand-ins of a demo must not hold the Mac up). A guest at rest is stopped without a question, as Claude is.
- While the history is shut the window has found no terminal of the host, so `apart::living_unseen` asks the link. `Some(n)` counts as terminals, as at ⌘Q, for the update and for the end of the Mac's day. `None` (another protocol, a silent host) is `Holding::is_unknown`: only the update asks then, because it ends the host with everybody in it; ⌘Q leaves the host alone.
- With a host the question about files comes first and goes on to the question about agents. The second one is opened by `window.defer`: Enter answers a dialog before it closes, and one opened at once would be closed in its place.
- `Link::living()` counts guests too: `Welcome::guests` says how many sit at the host, a frame `Guests` tells every change. An older window skips the frame, an older host sends no number and has no guests.
