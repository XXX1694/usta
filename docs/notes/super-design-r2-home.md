## Changelog

- The morning on Home says which secret file went into a commit without cutting the words off, also in a small window and with large text.
- A session that waits for you says so once: the pill with the time. The second time and the second amber dot are gone.
- When you answer a question on Home, the branches in the overview stay where they are instead of jumping under each other.
- When the night unfolds, the new rows appear once there is room for them, and the band of the limit stays in one piece.
- A stopped task of the night says "Stopped, it went in circles" without a cut-off tail; the whole reason is a click away.
- Russian: "Готово пять", "Не отправлено пять", and the field of a new task is called "Запуск".

## Design

- **A row of a sheet that opens** (`home/sheeted.rs`): its letters come only when 72 % of the row is uncovered, so a cut line never stands over its neighbour. What runs through all rows, the band of the limit, the line of now and the moment under the pointer, lies beneath from the first frame (`Rung::beneath`).
- **The overview of Home keeps its order while it is looked at** (`overview/leaving.rs`, `in_place`): who needs you is first when Home opens; later a branch changes its word and its ink, never its place, and a new one comes under the known ones. Who leaves folds where it stood.
- **The column of outcomes in the night** is as wide as the longest warning about a secret needs (`night/said.rs`). A file name too long for that loses its middle, never its ending and never the words after it. Any other outcome goes whole or gives way to its one word.
