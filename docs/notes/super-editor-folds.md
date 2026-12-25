## Changelog

- Blocks fold with ⌥⌘[ and unfold with ⌥⌘]; the palette folds and unfolds everything.
- The bracket beside the cursor and its other end are framed.

## Progress

- ⌘W closes the file when the keyboard stands on its tab. It used to close the window.
- 2026-12-25. A line inside a fold is opened when anything goes to it: a mistake, a found place, a link, a line of the palette (`document/folds`). Before that the cursor stood where nobody saw it.
- The pair of brackets (`document/pair`) skips words and remarks line by line, looks no further than 1 000 rows. A bracket inside a remark or words of many lines may be paired.
- C, Java, Ruby, shell and SQL have no grammar here; they fold by their indents (`editor/indents`), up to 20 000 lines.
