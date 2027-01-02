## Changelog

- Home names only what is there: with nothing ready the word Ready is gone, the queue has a capsule of its own with its number, and what happened while you were away stands right at the top of its lane.
- When the first session gets ready, the queue below it moves down smoothly and the cards beside it no longer blink.
- Lanes of Home that go on below the window end in a fine line instead of a bare cut.
- A session that ends with a question shows the question itself on Home, also while many wait.
- The form of a schedule says its next run when you change it, promises none for a schedule that is off, and warns when nobody checks the result.
- "Overnight, at 02:00" in a new task looks like the button it is.
- Two sessions that will collide show the whole folder of the file.
- A task of the queue that waits for room says "when a place is free", and "on weekdays" no longer breaks in two.

## Design

- **A capsule of the lane `Ready` names only what lies right under it** (`home/sections.rs`, `spaced`): `Ready`, `Queue`, `On a schedule`, `While you were away`, `At rest`. The first of them heads the lane without room above it, each later one has `OVER_A_CAPSULE`, a line of its own that opens with what came, so no capsule jumps. `Needs you` and `Working` keep their capsules while empty. This overrules "`Ready` side by side under flat capsules" of 0.13 where nothing is ready.
- **What is pressed for a whole section stands in a capsule at the right of its heading**: `Pause` and the dots of the queue, the dots of `While you were away`. The card under it does not say the name again.
- **Home is cut by a hairline at its foot** while more than the gap under the last island lies below (`page::cut_where_it_goes_on`).
- **A card that changes its lane stands in neither of them** (`Placed::has_left_its_column`): its old room closes and its new one opens, and its neighbours keep their places. Until now the new room stood open in one frame.
