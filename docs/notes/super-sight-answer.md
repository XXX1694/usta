## Changelog

- An answer to a card no longer moves the chat. The card folds from below while the line above the message box comes back, and what you read stays where it is.
- A command of a helper that you allowed or denied stands for a moment under its line, then lives among its steps.
- While a card waits, the line above the message box says so and for how long: "Waiting for your answer". The line of the closed message box is quiet until you lean into it.

## Progress

- The jump was 70 pt for 7 frames: the foot of the chat grew by the row of Auto, Opus, High and the status line, and a list that follows its end went up with it. Now the list lets go of its end while a card folds (`session/settling.rs`) and takes it again after; the card gives back exactly what the foot took.
- `still_text` looks at every drawn frame, also those between two settled ones: Allow, Always allow, Deny, a question, a plan, the main agent, two answers in a row, words that come with the answer, a reader further up, reduced motion, at three sizes.
- A card that left in one batch with a new row went away in one frame, without a word. It folds as well now.

## Design

- **An answer moves nothing above the card.** What was asked fades within 60 ms, the plate folds over 360 ms from the height the foot left it, the word of the answer comes at 50 ms over 120.
- A command of a helper that was allowed or denied stands as a quiet row for 1.6 s. When another card waits, its room is worth more and there is no such row.
- Under an open card the status line has the amber eagle, "Waiting for your answer" and the time. In a window lower than 700 pt there is no such line, the command needs the room.
- The line of the message box under an open card is `border`; `foreground` once somebody clicked into the box or something is written there. Never turquoise.
