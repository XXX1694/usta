# super/candy-changes, after the papers of 0.7.0

## Progress

- The head of the sheet of a PR and its road said Merged half a second before the button did. Now all three say it at once (`is_on_its_way_to_main`).
- Merged stood whole for 0.38 s, measured on the film. The 0.6 s now begin when the new ending is there.

- The words under the heading of the sheet dropped by 6 pt when it became Merged, because that one is larger. The heading has one height now (`road::HEADING_OF_A_PR`).

## Design

In "One button on one place" of `docs/DESIGN.md`: instead of "the answer is read for 0.6 s (`DONE_STANDS`), then it turns" read "the answer stands whole for 0.6 s (`DONE_STANDS`), and the head of the sheet and the road say Merged only when the button does. Then it turns".
