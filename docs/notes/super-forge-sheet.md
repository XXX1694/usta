## Changelog
- The pull request of a session opens in Changes when there is nothing to commit: its checks with the failed one unfolded, the lines of the log around the error, and the comments nobody resolved.
- Give to Claude puts the log of a failed check or the comments into the message box, beside what you have already written. Nothing is sent until you send it.

## Progress
- `ade_forge::cut` takes the lines around `##[error]` out of a log of a job; without one it looks for lines that name a cause. Keys are veiled by `ade_core::given` before the text is drawn or written.
- The log is read once for a job and kept in memory; a new head of the PR reads anew.
- The sheet stands over the files only on demand (`PR 42 …` over the foot), and leads back with Files.
- Texts of the sheet go through `widgets::plain`, so a window test can read them with `texts(window)`.

## Design
- `size::CHECK` is the height of a row of a check, `layout::{PR_TITLE_LINES, COMMENT_LINES}` cut a title and a comment.
- Someone outside of the repository is called `outside` beside the name, and hidden text that was removed is told under the comment.
