# cursor/glass-motion-pills-8d70

B-47, the pill piece: a pill that changes its place in the strip travels there.

## Changelog

- A pill that changes its place travels 430 ms on the same spring as a row of the list; the others part. Farther than five pill slots it goes out in 60 ms and comes up in its place in 170 ms. With Reduce motion it is simply there. `strip_order::a_session_that_asks_travels_to_its_new_place_when_no_hand_is_near`, `strip_order::with_reduce_motion_a_pill_that_asks_is_at_its_new_place_at_once`.
- The plate under the open pill still glides. While that pill travels the plate hides and the travelling pill wears it.

## Progress

- **Done.** Strip pills reuse `sidebar::Rooms`; `room()` is the pill width plus `BETWEEN`, so the stacked "top" is the left of the pill. Travellers are drawn absolute, as in the sidebar.
- Working-pill running sign and island leave are unchanged.

## Design

- Horizontal twin of the sidebar list: same `Rooms`, same `Travel`, same near/far rule. Flat travellers on chrome ground, no glow.
