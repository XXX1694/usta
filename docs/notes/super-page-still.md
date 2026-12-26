# The page of code at rest

## Changelog
- Typing in a file with many mistakes is quick: a letter moves the marks in sight at once, the rest follow when typing rests. The chat beside the code is not drawn anew at every letter.

## Progress
- The page of code was measured for the first time with the page open: the figures of run 51849946079 (2.4 to 6.3 ms) were taken without it, a key cost 0.09 million instructions there. A letter in a file of 10,000 lines with 1,000 mistakes, 20 tabs and the chat beside it cost 60.3 million instructions in the frame a person sees, now 17.3: 37 went into laying every mark again (`editor/document/mistakes.rs`), 5.6 into the panel with the chat, which is kept now (`kept.rs`).
- `render_frame` of the kit draws the whole window past every cache. The measure of a key keeps that line and prints the frame a person sees beside it, `page_*_by_itself`; the second one closes C-09 (decision 31 of the lead).
- The tree of 50,000 files was never measured beyond its first line: a `uniform_list` is not known to the tests, the measure looks for the tree around it now.
- A large diff costs what it cost: against v0.5.1-beta.28 a redraw 48.4 to 49.2 million instructions, a scroll 52.0 to 54.2. A Mac of GitHub (M1, virtual) takes 9 to 11 ms for the redraw that takes 2.9 on the M4 Pro the budgets were written on.
- Home with 48 long talks took 28 % more time than v0.5.1-beta.28 at 2 % more instructions (nine rounds on a Mac of GitHub, f4052e3cd). It was memory: the reads that miss the last cache (callgrind, 4 MB) were 247 and 493 thousand a frame, and 180 of the 245 more came from `Cockpit::collisions()`, which walked the shared files of 60 pairs, 1,500 each, at every draw to sort them. In one folder nothing clashes by its make, so nothing is walked: 301 thousand, 86.7 million instructions against 86.9. The time after it is not measured yet.
