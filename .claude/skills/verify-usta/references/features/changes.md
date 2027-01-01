# Changes

The panel shows what differs from the last commit, whoever changed it: files, lines, pictures. Lines can be commented, changed, staged and taken back.

## Sub-features

- `changes-live`: shows an edit as soon as it is on the disk.
- `changes-list`: begins with the list of files, a click leads to the file.
- `changes-viewed`: `Viewed` folds a file until it changes again.
- `changes-side`: one column or side by side.
- `changes-comment`: a comment on a line goes into the message box. The file and the line stand there as a mention; a path with a space stands in quotes, `@"release notes.md#L3"`.
- `changes-edit`: changes a line where it is read.
- `changes-stage`: stages a file or takes it out.
- `changes-revert`: takes one change or one file back, with an undo.
- `changes-discard-all`: discards all edits after a question, with one undo.
- `changes-pictures`: a changed picture stands before and after.
- `changes-shared`: tells two agents in one file apart.
- `changes-no-git`: without git shows the edits of the agent and offers `Set up git`.

## How to get to it (user POV)

- `cmd-shift-g`, the tab `Changes`, `Review` on Home, the changes cell of the bar.

## Driving it with the driver

One picture: `scripts/play.sh feature changes`.

Preconditions:

- Scene `chat`. For real files `--data` and a git project of one's own making.

Steps:

- **Open.** `key cmd-shift-g`. The panel shows the files and the keyboard stands in the message of the commit.
- **Comment.** Walk with `tab` into a file and `key down` to a line, `key enter`, `type why?`. `id:comment-send` puts it into the message box.
- **Discard.** `click id:changes-more`, `Discard all…`. A question names the number of files.

## Gotchas

- Nothing of the demo lies on the disk of the person: a discard there proves only the window.
- Beside a pinned panel a comment goes to the session of the panel, not to the open chat.
- Without a branch the button makes one first.
- A folder the Mac cannot watch says `Changes are not followed live here` under the files; `Refresh` (`id:changes-read-anew`) reads it anew. No scene shows it: a test sets it.
- A comment of many lines keeps its colour on every line of a hunk. A hunk that begins inside one starts as code. A text of many lines is followed only from the first line of its file.
