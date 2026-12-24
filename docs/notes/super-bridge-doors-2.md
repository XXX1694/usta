## Changelog

- What an agent does never reaches a proxy any more: Usta's hooks ignore `http_proxy` and `~/.curlrc`.
- When Usta could not watch over the agents for a while, the window says from when until when.

## Progress

- 2026-12-25. **A guard that got no answer from a living Usta refuses the call** ("Usta could not finish checking this call. Do the same once more"): the way broke off, or the answer did not come within 2 s and `/alive` still answers or hangs up. Before, any program that could disturb the connection let a forbidden call pass, and so did a very busy Mac.
- When Usta is really gone the call goes on, as before. When Usta is frozen (`/alive` is reached and says nothing for 1 s) `endpoint.stalled` rests the guards for 30 s, as before.
- Nobody is held for ever: `endpoint.unheard` keeps the last loss and the seconds of silence so far, any hook that gets an answer removes it. After 60 s without a single answer the calls go on. A gap between two losses counts for 20 s at most, one of more than 10 minutes begins anew: two losses an hour apart are no silence, and an agent that comes back slowly is still not held for ever. This is needed because a frozen Usta is not reached at all any more once 128 calls wait at its door.
- Whenever the guards rested, the window says from when until when, and the line stays until the person takes it away. The script writes the times into `endpoint.rested`, `rested.rs` reads it together with the address every 5 s; the journal has them too.
- A `PreToolUse` that Usta cannot read (half of an emoji in the text of an edit) is refused, before it passed in silence.
- `curl` is called with `-q --noproxy '*'`: with `http_proxy` in the environment of the agent, or a proxy in `~/.curlrc`, the key and what every call says went to the proxy. The tools (`tools.rs`) speak through a socket of their own and never read those.
- Up to 1,024 connections may be without the key (`server/gate.rs`), nobody is put out before he had 50 ms. Whoever is put out is cut off without a goodbye (`set_zero_linger`): a polite end leaves the pair of ports taken for 30 s, and 900 strangers who come back at once used up all 16,384 of them.
