# The recorder

The recorder listens to the event bus and writes what it hears into the store (`spawn_recorder`). The window shows the feed from memory, so nobody notices at once when something was not written. It only shows after a restart.

- **A failed write loses nothing.** What could not be written is kept and written later, before anything newer, so the order in the store is the order on the bus.
- **It tries again by itself**, a few times a second at first, also when no new event arrives. Another program may hold the database for a minute.
- **One event the store refuses for good** (a constraint, not a busy or full database) is given up alone and logged. The ones before and after it are written.
- **`flush` tells the truth**: true only when everything published before it is in the store, false when a write failed. It never waits longer than thirty seconds.
- **At the end**, when the bus is closed, it goes on trying for at least five seconds before it gives up what is left.
- **Its memory has a limit.** Beyond 50,000 events that wait, the oldest are given up.
