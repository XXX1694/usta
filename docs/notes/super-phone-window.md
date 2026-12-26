## Changelog

- Answer a session from your phone: the sign of a phone in the head of a session, "Send to phone", and a code to scan. Usta says whether the link stands, and what is missing when it does not.
- The night queue can go to the phone too, all of it or one task.
- Usta never says "Allowed" before the command ran, and tells you when a command ran although you denied it.

## Progress

- 2026-12-26. **The phone in the window** (`closed::Part::Phone`, shut in a release: no sign, no commands, no settings, and the words of the race stay as they were). `ade-ui/src/phone/`: `stand.rs` what is shown, `reason.rs` every lack with its words and its button, `card.rs`, `sign.rs`, `qr.rs`, `told.rs` the words of the race. `cockpit/phone.rs` asks and never types, but for one thing: "Disconnect in the terminal…" opens the panel of Claude Code, the person presses Disconnect.
- What is missing is known before anybody asks (`ade_bridge::phone::known_before`: the version, the sign-in) and goes to the host with the outfit, so a night without a sign-in for the phone starts its tasks without it and says so in the queue and in the morning.
- One pass over all that waits (⌘⇧A) shows the same cards, so what waits on the phone is read there and answered nowhere but on the phone or in the terminal.
- The card says what a wish waits for: the turn, or an empty line in the terminal. It looks at the line again a second after every word about such a session, the terminal tells nobody that it was cleared. In a turn "Disconnect" is shut and says when it opens; after the press the code is gone and the card says what is left to press. A toast promises "Press Disconnect there" only when the command went.
- A request that has an answer takes no second one, wherever the second is pressed (`Cockpit::is_answered_already`).
- Only a denial that was given in this window calls the person with a system notification when the command ran all the same; an old row of a race read again after a start calls nobody.
- The words of the phone are said in Kazakh too (`words/kk/phone.toml`), nobody has proofread them yet.
- What a guard asks about (`Guards::would_ask`: what is final, text of strangers, a secret in a commit) is held even when other questions are shown on the phone.

## Design

- The sign of the phone stands before Pin. Quiet and without a word while there is no link; with a link the word "On the phone" in the ink of the text. Never turquoise (it is no agent) and never amber (nothing waits). In a tight head the quiet sign goes into the session's menu.
- The word opens in `motion::BASE` when the link comes, and is simply there with Reduce motion. Its card is a popover of `width::PHONE` 296: the state, one quiet line, one neutral action. The code is black on a white plate in every theme, 3 px a module, four modules of quiet around it.
- A request that is answered elsewhere keeps its card, whole, with "Answer on the phone or in the terminal" and one button; its options stand without digits and without a hover. The sidebar and Home say what it asks, as for any other question, and the button of Home leads to the terminal of the agent.
- "You denied it, but it ran" is bold, stays, and goes to a line of its own when the chat is narrow; the command is always seen.
