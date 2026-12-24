## Progress

- 2026-12-25. **A guard that got no answer from a living Usta refuses the call** ("Usta could not finish checking this call. Do the same once more"): the way broke off, or the answer did not come within 2 s and `/alive` still answers or hangs up. Before, any program that could disturb the connection let a forbidden call pass, and so did a very busy Mac.
- When Usta is really gone the call goes on, as before. When Usta is frozen (`/alive` is reached and says nothing for 1 s) `endpoint.stalled` rests the guards for 30 s, as before.
- Nobody is held for ever: `endpoint.unheard` keeps when the first call was refused this way, any hook that gets an answer removes it. After 60 s without a single answer the calls go on. This is needed because a frozen Usta is not reached at all any more once 128 calls wait at its door.
- Up to 1,024 connections may be without the key (`server/gate.rs`), nobody is put out before he had 50 ms. Whoever is put out is cut off without a goodbye (`set_zero_linger`): a polite end leaves the pair of ports taken for 30 s, and 900 strangers who come back at once used up all 16,384 of them.
