## Changelog

- The Mac stays awake while the checks of a pull request that Claude mends are running.
- "Go back to here" is no longer missing at a message that was sent right after a return.
- Both signs beside the hour of a message are whole, also in a narrow chat.

## Progress

- 2026-12-26. `Mend::need` (`ade-host/src/queue/mends/one.rs`): checks that run and a push GitHub has not seen yet are work for the Mac. Checks are waited for 6 hours, a push 10 minutes; under 20 % of battery the Mac may sleep as before.
- The list of points is merged, not replaced (`Backs::learns`): what came while it was read stays, what was known before and is gone from the disk goes.
