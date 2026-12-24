## Changelog

- When an agent stands before a question in its terminal, Usta calls you, also when Claude Code asks in words or a language Usta has never seen.
- Usta types nothing into a terminal whose prompt is not there.

## Progress

- 2026-12-25. **A question is known by its shape (F-16).** `terminal/choice.rs` reads the screen: below the last rule, or inside a box, stands a list with one pointer and a line that begins beside it. A prompt between two rules, or in a box, is a prompt, also with a list typed into it. The words "esc to cancel" and "enter to confirm" only confirm.
- The person is called when the same question stands for 3 s, or 10 s while the agent is at work, and it is not on the screen before them, no card covers it and no trouble is told. The window tells the engine (`UserReply::AsksInTerminal`), so Home, the sounds and the count of those who wait follow by themselves. The question is compared, not the screen: the snow and the animal of Claude Code move all the time.
- A terminal nobody draws told of its output only once, until it was drawn again. Every look now takes that word back (`waits_for_more`), so a session in the background is looked at too, at most twice a second and only while it prints.
- A menu the person opened, like `/config`, counts as a question once they look away from it.
- A screen that is neither (less, vim, `/help`) calls nobody. If the terminal has shown its prompt before and does not show it now, nothing is typed into it either.
- `crates/ade-ui/tests/fixtures/cli-screens`: 34 screens of Claude Code 2.1.351 and 2.1.358 recorded live and cleaned, and composed ones, which say so in their names. The test `no_word_of_the_screen_is_needed` replaces every Latin letter and expects the same reading. A new version of Claude Code is looked at by adding its screens there.
- Not recorded, only composed: the question about trust, the menu of the limit, the boxes of the 1.0 versions.
