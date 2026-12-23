The table renders every row, and each scroll lays out all of them again. At 2,416 rows one frame takes **48 ms**, three times what a smooth scroll allows.

- The header is not pinned because its parent is the scroller, not the table
- Column widths live in component state, so they are lost on reload

The header and the rows are separate files. Two subagents can take them at the same time.
