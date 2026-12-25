## Changelog

- When an agent stands before a question in its terminal, Usta calls you, also when Claude Code asks in words or a language Usta has never seen.
- Usta types nothing into a terminal whose prompt is not there.
- When you quit while the disk does not take your chats, Usta asks first and says how many lines would be lost.

## Progress

- 2026-12-25. **A question is known by its shape (F-16).** `terminal/choice.rs` reads the screen: below the last rule, or inside a box, stands a list with one pointer and a line that begins beside it. A prompt between two rules, or in a box, is a prompt, also with a list typed into it. The words "esc to cancel" and "enter to confirm" below the last rule decide before anything else, because a menu may stand in the place of the prompt.
- The person is called when the same question stands for 3 s, or 10 s while the agent is at work, and it is not on the screen before them, no card covers it and no trouble is told. The window tells the engine (`UserReply::AsksInTerminal`), so Home, the sounds and the count of those who wait follow by themselves. The question is compared, not the screen: the snow and the animal of Claude Code move all the time.
- A terminal nobody draws told of its output only once, until it was drawn again. Every look now takes that word back (`waits_for_more`), so a session in the background is looked at too, at most twice a second and only while it prints.
- A menu the person opened, like `/config`, counts as a question once they look away from it.
- Without any rule in sight, in a low terminal or under a long question, a list within the last rows of the screen is a question too. Not known that way: `/theme`, whose preview follows the list.
- The name of a session (`/rename`) stands in the upper rule of the prompt and eats it up in a narrow window: at 30 columns nothing of it is left but one sign at the end. A line that ends in a rule and is as long as a full one counts as a rule.
- A screen that is neither (less, vim, `/help`) calls nobody. If the terminal has shown its prompt before and does not show it now, nothing is typed into it either.
- `crates/ade-ui/tests/fixtures/cli-screens`: 38 screens of Claude Code 2.1.351 and 2.1.358 recorded live and cleaned, and composed ones, which say so in their names. The test `no_word_of_the_screen_is_needed` replaces every Latin letter and expects the same reading. A new version of Claude Code is looked at by adding its screens there.
- Not recorded, only composed: the question about trust, the menu of the limit, the boxes of the 1.0 versions.
- **What waits for the disk, after the review of F-10.** Beyond the bound only lines of a chat are lost, a session and a project never: they are put aside, in their last state, and written first (`backlog.rs`, `put_aside`). If the store refuses a session itself five times, its chat says so, and the same row says so when it came again after all.
- Quitting asks when the disk refuses, and also when the recorder is more than 4,096 events behind a healthy disk. It counts lines of chats, not every event.
- `Recorder::writes()` gives the window a handle to the recorder: `unsaved()` for the question at quitting, `flush()` for the reading after a lag. That reading comes at once and, when the recorder is behind, once more after everything was written, so a card at the end of a burst reaches the screen.
