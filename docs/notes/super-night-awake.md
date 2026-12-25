## Changelog

- This Mac does not fall asleep while an agent works, and may sleep again a minute after the last one is done. On a battery under 20 % it is left alone.

## Progress

- 2026-12-25. **The host keeps the Mac awake** (`ade-host/src/awake.rs`, `awake/door.rs`). An IOKit assertion `PreventUserIdleSystemSleep` named "Usta: agents at work": the screen goes dark as usual, and macOS forgets it with the process, however it ends.
  - It stands while a session works and for 60 s after the last one. It is made for 15 minutes and anew every 5, so a host that hangs does not hold the Mac for ever.
  - The power is asked once a minute. Under 20 % without a cable the Mac may sleep, from 25 % or with a cable it is kept again.
  - `Awake::stands` tells the queue what the power is and whether it is low; `Need::OnlyWhenPlugged` is for a queue that waits for a limit. Nothing asks for either yet.
- The functions of IOKit are declared by hand beside `core-foundation`, which the host has already: six of them, and no new crate.

## Known issues

- This holds off the sleep of a Mac nobody touches. What a closed lid does has to be tried on a real Mac by its owner.
- The words about it (the tooltip at Working, the question at quitting, the battery in the head of the queue) are not in the window yet.
