## Changelog

- A plan can be answered step by step: point at a step and press the sign in place of its number, or press the number itself, and write under it. Enter sends everything back as one text, "Step 2: ...".

## Progress

- `cards/steps.rs` finds the numbered steps of a plan (a list or numbered headings), with the numbers that are drawn. `cards/notes.rs` holds what is written under them. The field stands inside the text: a fence with a name made of the card's id is put under the step and drawn as the field, so a plan can never bring such a fence of its own.
- The words go with Deny (`Held::words`): the notes in the order of the steps, then what is written in Reply.

## Design

- The sign of a note stands where the number of the step is, only under the pointer. The text does not move and is never covered.
- While something is written, Keep planning is the filled button and both approvals are shut: an approval cannot carry words, and they would be lost.
- An empty note leaves with Escape, or when another one opens. A note with words stays.
