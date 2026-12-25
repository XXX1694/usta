## Changelog

- The eagle shows what Claude does: lines light up at its beak while it reads, the head is written while it writes, thoughts run through it while it thinks, and it fills from below while it checks. When Claude waits for you it opens its eye and blinks once.
- The list of sessions has small signs of the same meanings: two lines, a stroke, three dots, a square.

## Progress

- `berkut/`: `reads.rs`, `checks.rs` and `asks.rs` draw the new states, `small.rs` the signs of a list, `turn.rs` how one state gives way to another. `Mood::at_rest` is what Reduce motion shows, so the state is read from the form without any motion.
- `session/life.rs` keeps the state of the sign by session; how full the head is comes from the approved checks of the project, a check of the agent itself fills nothing.

## Design

- **Five states of the agent** (`berkut`, 2.4 s a round, `motion::MARK`): reads, writes, thinks, checks, waits for you. An old state goes in 60 ms, the new one comes in 120, and never sooner than 400 ms after the last one. The head keeps its place and its size.
- **In a list** the signs do not move (`berkut::small_sign`, `size::DOT`): two lines reads, a slanted stroke writes, three dots thinks, an empty square checks, a full circle waits for you. A ring stays for a session that waits for its agents, a quiet ring for a silent or a starting one.
- **Reduce motion**: all lines lit, half the head written, the thought in its middle, the border with its fill, the eye open.
