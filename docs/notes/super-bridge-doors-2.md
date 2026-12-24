## Progress

- 2026-12-25. **A guard that got no answer from a living Usta refuses the call** ("Usta could not finish checking this call. Do the same once more"): the way broke off, or the answer did not come within 2 s and `/alive` still answers or hangs up. Before, any program that could disturb the connection let a forbidden call pass, and so did a very busy Mac.
- When Usta is really gone the call goes on, as before. When Usta is frozen (`/alive` is reached and says nothing for 1 s) `endpoint.stalled` rests the guards for 30 s, as before. A frozen Usta is not reached at all any more once 128 calls wait at its door; then the mark decides: if it is there, nobody was heard since Usta froze, and the call goes on. Without the mark it is a crowd of strangers, and the call is refused.
