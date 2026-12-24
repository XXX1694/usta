## Changelog

- Quit in the Dock asks what ⌘Q asks while agents work.
- Logging out, restarting and shutting down the Mac wait for your answer while an agent works: Usta says who stops and what is saved. Nobody works, nobody asks.

## Progress

- 2026-12-25. **The system asks before it ends Usta** (`ade-ui/src/quit/`). GPUI has no `applicationShouldTerminate:`, so `quit/native.rs` adds it to the delegate class of GPUI before the app runs (`class_addMethod`; a test holds that ours is the one that answers). A quit that carries no Apple event is one of Usta itself and goes at once: GPUI sends it from a block of the main queue, and to wait there would stop the queue for good.
  - A quit from outside always gets "later". Nobody works: Usta stores what is left (the usual 3 s) and says yes. Somebody works and the Dock asked: Usta says no and asks the question of ⌘Q, so nothing waits. Somebody works and the Mac wants to log out, restart or shut down (`why?` in the event): the Mac waits for the answer.
  - One term of 25 s holds for the question and for all that follows a yes: 3 s of it are kept for storing, 8 s when a scenario runs and its devices get their settings back. Nobody answers in time: the answer is no, the question goes and the agents go on. macOS should then say itself that Usta interrupted the logout. How long macOS waits is not documented where we looked: a developer measured about 30 s in 2008, from memory it was 45 s. 25 s stay under both.
  - For the Mac a Claude session at rest is not a reason to ask, its conversation is saved. One that waits for an answer is, and so is one whose agent left a command running (a build, a server): `TaskSession::commands_left_running`, counted when a command goes to the background, set right by the list in the main agent's `Stop`, zero again when Claude starts, resumes or leaves. ⌘Q names it apart: "One agent left a command running".
  - A question nobody called for in this window has the keyboard on Cancel: Enter meant for a message stops nobody. ⌘Q keeps it on the answer.
  - A minimised window is taken out of the Dock before the question (`deminiaturize:`, GPUI has no call for it). Not seen live.
- N-03 adds "Leave them working": `dialogs::decide` takes a second answer beside the first, `quit::may_go` is the only place that turns an answer into yes or no for macOS.
- A driven build can ask itself to quit: `USTA_DRIVER_QUITS="<ms>:<reason> <ms>:<reason>"` with `logo`, `rest`, `shut` or nothing after the colon. The event goes through the real AppKit. From another process macOS would ask the person for consent.

## Design

- The question of the Mac names who stops and when: "3 agents stop when you log out", under it what is saved, the red answer says both acts ("Stop and log out").

## Known issues

- An empty `MERGE_HEAD` is moved aside for 5 s (`ade-git/src/undo.rs`). Another git that stands still for longer between opening and writing it loses its mark. What Usta had no time to give back, it gives back before the next merge.
- An empty `MERGE_HEAD` that is older than the merge (a power cut, a killed git of somebody else) still reads as a merge that is not finished. `git merge --abort` in the terminal takes it away.
- A command an agent left running is forgotten only at its next `Stop`. When it ends by itself, or somebody stops it in the terminal, every question until then still names it.
