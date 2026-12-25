# Home that rests, the numbers of 0.7.0

## Changelog
- A long chat scrolls and redraws lighter: the button that keeps a decision is made for the answer under the pointer only.

## Progress
- In place of the line "Measured in instructions of a frame" of Home that rests, whose numbers were of f5161371. Measured in instructions of a frame (callgrind on Linux, the same program twice differs by 0.01 %), v0.5.1-beta.28 to 0.7.0 at 201b2f5d, the black look. Home, 48 sessions in 12 projects: an update of one session 85.4 to 77.4 million, the same after 2,000 events a session 86.7 to 83.2, a draw where nothing changed 8.4 to 5.7. The chat, 6,000 events: an event a frame 31.7 to 30.3, a scroll 31.8 to 28.7, a redraw 30.5 to 28.7. In each of the six looks every one of these lines is lighter than it was.
- Between f5161371 and 201b2f5d an update of one session on Home grew from 73.1 to 77.4 million; what grew was not looked for.
- Time on a Mac of GitHub was measured once, nine rounds, at c9433594, before the button was mended: Home within 3 % and the start 1 % faster, but the scroll of the chat 17 %, its redraw 18 % and an open session at rest with an agent at work 15 % slower than v0.5.1-beta.28. The time after the mending is not measured.
- The button that keeps a decision was built for every answer of the chat and seen only under the pointer. It is built for the answer the pointer is on, for an answer already kept and for a screen reader (`session/items.rs`), held by `decided::the_mark_of_a_decision_takes_no_room_in_the_chat`.
