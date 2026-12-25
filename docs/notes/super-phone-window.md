## Changelog

- Answer a session from your phone: the sign of a phone in the head of a session, "Send to phone", and a code to scan. Usta says whether the link stands, and what is missing when it does not.
- The night queue can go to the phone too, all of it or one task.
- Usta never says "Allowed" before the command ran, and tells you when a command ran although you denied it.

## Progress

- 2026-12-26. **The phone in the window** (`closed::Part::Phone`, shut in a release: no sign, no commands, no settings, and the words of the race stay as they were). `ade-ui/src/phone/`: `stand.rs` what is shown, `reason.rs` every lack with its words and its button, `card.rs`, `sign.rs`, `qr.rs`, `told.rs` the words of the race. `cockpit/phone.rs` asks and never types, but for one thing: "Disconnect in the terminal…" opens the panel of Claude Code, the person presses Disconnect.
- What is missing is known before anybody asks (`ade_bridge::phone::known_before`: the version, the sign-in) and goes to the host with the outfit, so a night without a sign-in for the phone starts its tasks without it and says so in the queue and in the morning.
- A request that has an answer takes no second one, wherever the second is pressed (`Cockpit::is_answered_already`).
- Not made: the word beside the sign does not glide open in 160 ms, it is simply there.

## Design

- The sign of the phone stands before Pin. Quiet and without a word while there is no link; with a link the word "On the phone" in the ink of the text. Never turquoise (it is no agent) and never amber (nothing waits). In a tight head the quiet sign goes into the session's menu.
- Its card is a popover of `width::PHONE` 296: the state, one quiet line, one neutral action. The code is black on a white plate in every theme, 3 px a module, four modules of quiet around it.
- A request that is answered elsewhere keeps its card, whole, with "Answer on the phone or in the terminal" and one button; its options stand without digits and without a hover.
