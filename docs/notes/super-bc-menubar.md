# super/bc-menubar

## Changelog

- **Somebody waits and the window is closed.** While no window of Usta is open and an agent works or waits, a sign stands in the menu bar of macOS: the mark of Usta and the number of those who wait. Its menu says how many work and names every session that waits, with the words its card has on Home.
- A press on a session in that menu opens Usta on it. `Open Usta`, and a click on Usta in the Dock, open it on Home.
- A request that Home would let you grant, and that is read whole in three lines, is answered in the menu with `Allow` or `Deny`; a question with fixed answers with one of them. Everything else is only opened.
- `Settings` > `System` > `Sign in the menu bar` turns the sign off. It is on by default.

## Progress

- Б-30 (issue 142). The sign is a program of its own, the window's program started as `--menu-bar shown --data <store>` by the host and ended by it. The host starts it when three things hold: the last outfit of a window said the person wants it, no window is attached, and the roll of the host names somebody who works or waits. The process and the threads that keep terminals and agents never touch AppKit and never wait for the sign: it is served by one task over an outbox, as a window is, and a sign that does not read is let go.
- Why pipes and not the socket of the host: the door of the host refuses every program that descends from the host (`Stranger::OfAnAgent`), which is what keeps agents out. A child the host starts itself would need a hole in that check or a trick to lose its parent. The two pipes of the child need no check of who is at the other end and open no new door. The words on the pipes are the frames of a window, so the answer of the sign goes through `Windows::takes` and its guard of shown cards like the answer of a window.
- What the sign may say is one thing: `Publish` of a reply that is `AllowOnce` or `Deny` without a reason, or one chosen answer, for a card it was shown. Its loop in the host knows no other word, so a terminal, typing, a stop, a mode or an event of another kind cannot come from it (`lamp::who_waits_with_the_window_closed_is_told_and_answered_through_the_guard`).
- The menu offers an answer only where `home::wants::Wants::of_event` offers one, the same function as the card on Home, and only when the command fits three lines of 72 letters. What is longer is opened.
- To macOS a program in `Usta.app/Contents/MacOS` that shows a sign is Usta itself: a probe with an invisible helper in a throwaway bundle showed that `open -a` and the Dock then reach the helper and start nothing. So the sign answers a reopen by opening the window, and it opens the window as a new instance (`open -n -a <bundle> --args …`). Outside a bundle the window is started through a shell that leaves at once, so that it is no child of the host.
- A test never lights a sign: a window of a test, of the driver or with `--smoke` never says that a sign is wanted, the host of a test has no program for it, and `--menu-bar unseen` builds the menu of AppKit without a status item and prints it.
- What counts as work is what the host already counts to keep the Mac awake: a session that works, and a task of the queue in `Preparing`, `Starting`, `Working` or `Checking`, each once. Without the tasks the sign would leave and come back between two tasks of a night. A session that only waits for its limit is named in the menu and not in the number beside the mark.
- A sign that falls is tried three times for one need, 5 and 10 s apart, and then only after the need ended once: a window was open or nobody worked.
- Not proven, and for the eyes of a person only: how the sign looks in the menu bar, where macOS puts it, that a press opens the window in front. Nobody may put a sign into the menu bar of the person from a test.
- Known: after a logout the host may live on without a screen; the sign then does not come. The words of a session that waits without a card are as old as the last change of the roll.
- `launch.rs` and `serve.rs` stood at the limit of 400 lines: the tests of the first went into `launch/tests.rs`, and letting a window in went from the second into `serve/comes.rs`.

## Design

- The sign in the menu bar is the mark of Usta as a template picture of 18 points, so macOS tints it for a light and a dark bar, with the count of those who wait as plain digits beside it. No colour, no badge, no motion.
- Its menu is flat: what cannot be pressed is a plain line, an answer stands indented under its session, and one rule parts the count, the sessions and `Open Usta`.
