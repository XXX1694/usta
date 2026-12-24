## Changelog

- An answer goes only to the command you saw on the card.
- Usta says so when another program changed the way agents reach it.
- A session whose part of Usta hangs is picked up again after some seconds, and a broken check no longer holds up the end of a turn.

## Progress

- 2026-12-25. **After the two reviews of F-05.** The number of a question counts together with the tool and its whole input (`visit.rs`): the same number with another command is another card with a row of its own.
- The address is announced after the history is read (`Bridge::start_unannounced`, `Address::announce`), so a hook that waited for the next Usta meets one that knows its sessions. A guard waits up to 1 s for a session it does not know, but only when the call would be forbidden to a leading session; if the session stays unknown, the call passes and the journal says so.
- The key is checked before a body is read. A connection has 0.5 s to show it, and no more than 1,024 may be without it: the next one puts out the oldest, but nobody before he had 50 ms (`server/gate.rs`). Of 50,928 real keys 99.9 % came within 17 ms and the last after 50 ms. Who has shown the key counts no more, so strangers cannot take a place from an agent. A call over 64 MiB is refused instead of passed. `/alive` answers only to the key.
- Only `questions` and our `answers` go back to Claude Code. Two questions with the same text are answered in the terminal, because the answers are kept by their text.
- The supervisor asks the engine every 5 s whether it is there and raises it after three silent looks; a session counts as silent when one message has held it that long. The checks after a turn are watched as well: a panic there ends the turn as "not checked".
- Every 5 s Usta compares `bridge/endpoint` and `bridge/pass` with what it wrote. A file that is gone is put back once. A changed one is only told, two programs could go on writing for ever; the line stays until the person takes it away.
- A hook that waited in vain for a gone Usta notes it for 30 s (`endpoint.gone-<mode>`), so the next calls take one look instead of 2 s, 1 s or 60 s.
- Known: any program of the same person can still answer in place of Usta by writing `endpoint`. The socket in a closed folder comes with the host process.
- For the host: after a start all sessions with living agents have to be read, not the last 48, or the ban does not know them.
