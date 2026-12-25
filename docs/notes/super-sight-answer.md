## Changelog

- An answer to a card no longer moves the chat. The card folds from below while the line above the message box comes back, and what you read stays where it is.
- What you denied a helper stays in the chat: "npm install … Denied". What you allowed stands there for a moment and then lives among its steps.
- While a card waits, the line above the message box says so and for how long: "Waiting for your answer". The line of the closed message box is quiet until you lean into it.

## Progress

- The jump was 70 pt for 7 frames: the foot of the chat grew by the row of Auto, Opus, High and the status line, and a list that follows its end went up with it. Now the list lets go of its end while a card folds (`session/settling.rs`) and takes it again after; the card gives back exactly what the foot took.
- A refused request of a helper stays an item of the main flow (`Timeline::place`), after a restart too; what Claude refused by itself goes to the steps of the helper as before.
- Whoever leaves the end of the feed says so in one place, `goes_elsewhere`; the scrollbar is noticed by the text that has moved.
- `still_text` looks at every drawn frame, also those between two settled ones: Allow, Always allow, Deny, a question, a plan, the main agent, two answers in a row, words that come with the answer, a reader further up, reduced motion, at three sizes.
- A card that left in one batch with a new row went away in one frame, without a word. It folds as well now.

## Design

- **An answer moves nothing above the card.** What was asked fades within 60 ms, the plate folds over 360 ms from the height the foot left it, the word of the answer comes at 50 ms over 120.
- A refusal of a helper's request stays in the feed as a quiet row, it is a decision of the person and the words of the agent after it are about it. An allowed command stands as the same row for 1.6 s and leaves only when nothing is under it; words that are already there are never moved. A new card takes the room of such a row at once.
- Under an open card the status line has the amber eagle, "Waiting for your answer" and the time. In a window lower than 700 pt there is no such line, the command needs the room.
- The line of the message box under an open card is `border`; `foreground` once somebody clicked into the box or something is written there. Never turquoise.
