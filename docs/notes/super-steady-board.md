## Changelog

- A finished lane of the board keeps its own last screen. When its phone went on to the next lane at once, the screen of that lane could stay in its place, dark instead of light.

## Progress

- 2026-12-25. **The last screen of a lane is its own.** The board took the newest picture of the phone when the window heard that the lane was over. By then the phone could be with the next lane: in the test 1.26 s later. The runner now lets a `Curtain` fall in the moment before it puts the settings back, and the painter hands that lane no picture taken after it. If the painter was late as well, the picture is a little older, but never somebody else's.
- 2026-12-25. `board_start::a_lane_is_taken_over_and_given_back` clicked on a lane that could be over already: the demo phone needs a second or two for all its steps, a busy Mac longer for one frame. A click after the end gives the same failure. The phone keeps time by hand there now and stands still while the test holds it.
- 2026-12-25. `glass::tests::the_newest_of_many_pictures…` wanted the newest picture within a second and got it later on a busy Mac. That no picture waits in a line is counted now: after the last one the painter shows at most what it had begun and the newest.
