# Tables

A table is a text of rows with fields between semicolons. `read_table(text)` returns a list of
rows; a row is a list of fields; a field is a `str`, or `None` when there is no value.
`write_table(rows)` makes a text of such a list.

## Reading

1. A line ends with `\n` or `\r\n`. The end of the last line is optional. A `\r` that is not
   followed by `\n` is an ordinary character.
2. A line that is empty or has only blanks is skipped. A line whose very first character is `#`
   is a comment and is skipped.
3. Every other line starts a row. Its fields are separated by `;`.
4. Blanks around a field are ignored.
5. A field that starts with `"` (after ignored blanks) is quoted. It goes to the next `"` that is
   not doubled. Inside, `""` stands for one `"`, and everything else stands for itself: blanks,
   semicolons, `#`, and line ends too, which are kept exactly as they are, `\r\n` as `\r\n`. A
   row can therefore take up several lines.
6. After the closing `"` only blanks may follow until the next `;` or the end of the line.
7. Every other field is bare. In a bare field a `"` is an ordinary character: `5" pipe` is a
   field with a `"` in it.
8. A bare field without any character is `None`. A quoted field without any character is the
   empty string.
9. All rows have as many fields as the first one.
10. A text without rows is the empty list.

| Text | Rows |
| - | - |
| `a; b ;c` | `[["a", "b", "c"]]` |
| `a;;""` | `[["a", None, ""]]` |
| `;` | `[[None, None]]` |
| `"a;b" ; "say ""hi"""` | `[["a;b", 'say "hi"']]` |

### Errors

The attribute `line` of the error is the number of a line. All lines of the text count, from 1,
also skipped ones and the ones inside quoted fields.

| Error | `line` |
| - | - |
| a quoted field is never closed | the line in which it starts |
| something other than a blank follows the closing `"` | the line of the closing `"` |
| a row has more or fewer fields than the first one | the line in which the row starts |

The text is read from the start to the end, and the first error is raised. The number of
fields of a row is checked when the row is complete.

## Writing

1. Every row becomes one row of the text, ended by `\n`. The fields are separated by `;` without
   blanks. The empty list becomes the empty text.
2. `None` becomes nothing.
3. A string is quoted only when it has to be. It has to be when it is empty; when it contains
   `;`, `"`, `\n` or `\r`; when it starts or ends with a blank; or when it is the first field of
   its row and starts with `#`. In a quoted string every `"` is doubled.
4. These lists cannot be written and are an error (without `line`): a row without fields, a
   row that has only one field and this field is `None`, and rows with different numbers of
   fields.

`write_table([["a", None, ""], ["#1", "x y", " z"]])` is `a;;""` and `"#1";x y;" z"`, each with
its line end.

`read_table(write_table(rows))` is equal to `rows` for every list that can be written.
