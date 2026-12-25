## Changelog

- After ten minutes away Home says what happened: "While you were away two got ready, one failed." The sessions stand in a section of their own until they are seen.

## Progress

- `cockpit/away.rs`: an absence begins when the window goes to the back or Usta is closed (`left_at` in `layout.json`) and counts from ten minutes on. News are sessions that came to rest within it and are not seen (`TaskSession::has_news`).
- Opening a session, Review and "Mark all as seen" set `seen_at`; it outlives a restart.
- `home/away.rs` fixes the list when Home opens or the person comes back, so a row never leaves under the hand: what was seen turns quiet and goes to Ready when Home opens again.
- A session at rest shows how long ago it came to rest, not when something about it last changed.

## Design

- "While you were away" stands between the question and Working, with the length of the absence at its end; what failed comes first and stands only here, though it counts among what needs you.
