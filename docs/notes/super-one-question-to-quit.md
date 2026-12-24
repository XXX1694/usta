## Changelog

- Quit in the Dock asks what ⌘Q asks while agents work.
- Logging out, restarting and shutting down the Mac wait for your answer while an agent works: Usta says who stops and what is saved. Nobody works, nobody asks.

## Progress

- 2026-12-25. **The system asks before it ends Usta** (`ade-ui/src/quit/`). GPUI has no `applicationShouldTerminate:`, so `quit/native.rs` adds it to the delegate class of GPUI before the app runs (`class_addMethod`; a test holds that ours is the one that answers). A quit that carries no Apple event is one of Usta itself and goes at once: GPUI sends it from a block of the main queue, and to wait there would stop the queue for good.
  - A quit from outside always gets "later". Nobody works: Usta stores what is left (the usual 3 s) and says yes. Somebody works and the Dock asked: Usta says no and asks the question of ⌘Q, so nothing waits. Somebody works and the Mac wants to log out, restart or shut down (`why?` in the event): the Mac waits for the answer.
  - Nobody answers for 25 s: the answer is no, the question goes and the agents go on. macOS should then say itself that Usta interrupted the logout. How long macOS waits is not documented where we looked: a developer measured about 30 s in 2008, from memory it was 45 s. 25 s and the 3 s for storing stay under both.
  - For the Mac a Claude session at rest is not a reason to ask, its conversation is saved. One that waits for an answer is.
- N-03 adds "Leave them working": `dialogs::decide` takes a second answer beside the first, `quit::may_go` is the only place that turns an answer into yes or no for macOS.
- A driven build can ask itself to quit: `USTA_DRIVER_QUITS="<ms>:<reason> <ms>:<reason>"` with `logo`, `rest`, `shut` or nothing after the colon. The event goes through the real AppKit. From another process macOS would ask the person for consent.

## Design

- The question of the Mac names who stops and when: "3 agents stop when you log out", under it what is saved, the red answer says both acts ("Stop and log out").
