## Changelog

- When the part of Usta that hears the agents breaks, it is back at once: open questions stay open, the bans hold on while Usta runs, and one line at the bottom of the window says what happened.

## Progress

- 2026-12-25. **The bridge raises itself (F-05).** `supervisor::keep_up` watches the three parts (door, engine, proofs). A part that ended or panicked begins again at once, then after 0.2, 0.4 … 30 s while it keeps falling (the door at most 1 s, because a guard waits 2 s for it). What a part knew lies outside its task, so sessions, open cards and running rows survive; only the one message it fell on is lost. The port stays bound the whole time.
- The bans no longer ask the engine: `guards.rs` learns who orchestrates straight from the bus (`EventBus::listen`, called in `publish` itself) and answers in the endpoint. The engine only draws the row. A guard waits for a fact from the engine for 0.5 s at most.
- Every question of a hook has a number, `X-Usta-Ask`. The engine knows a question that comes again and keeps its card, and the row of a card is derived from the number, so the next Usta draws it on the same row. The hook repeats itself when it reached nobody (every 0.2 s: a question 60 s, a guard 2 s, a note 1 s) and lets go at once when Usta was quit, because then the address is gone.
- The window follows `Bridge::falls()`. Falls less than a minute apart are one series and one line; it can be put away and comes back only with the next series.
- To drop a part in a test there is a door that exists only in the unit tests of the crate (`Incoming::Fall`).
- macOS checks a script it has never seen before its first run, one script after another: 0.6 s each, and 4 to 5 s for the first one while other builds run (measured with 1, 4 and 12 new scripts). The first hook after an update paid for that. Usta now runs a freshly written script once by itself. In tests a new script is run once (`macos_has_looked_at`) before anything is timed; without that a card came later than the 10 s a test waits, and under load the window tests that start a new script or shell time out the same way.
