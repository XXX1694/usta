# Path patterns

`match(pattern, path)` returns `True` when the pattern fits the whole path and `False` when it
does not. Upper and lower case are different.

A path is one or more names joined by `/`, like `src/app/main.py`. It never starts or ends with
`/` and never has `//`; callers take care of that. A name can have any other character.

A pattern is split at `/` into segments in the same way. An error in the pattern is raised for
every path, also when the path could not fit anyway.

## Inside a segment

1. `?` fits exactly one character. `*` fits any number of characters, also none. Neither fits
   a `/`.
2. `[...]` is a class and fits one of its characters. It has single characters and ranges like
   `a-z`, which include both ends and follow the code points. A range whose end comes before its
   start is an error.
3. `[!...]` fits one character that is not in the class. Only `!` has this meaning; `^` is an
   ordinary character.
4. A `]` directly after `[` or `[!` is a member of the class. So is a `-` directly after `[` or
   `[!`, directly after a range, or directly before the closing `]`.
5. Inside a class `*`, `?`, `{`, `}`, `,`, `[` and `\` are ordinary characters. A `/` inside a
   class is an error, and so is a class that is never closed: `[]` and `[!]` are not closed.
6. Outside a class `\` takes the next character as it is: `\*` fits a `*`. A `\` in front of
   `/` or at the end of the pattern is an error.
7. All other characters fit themselves; so do a `]` and a `,` outside of classes and braces.

## Names that start with a point

8. A name that starts with `.` is hidden. A segment fits a hidden name only when the segment
   itself starts with a written point, `.` or `\.`. So neither `*` nor `*.py`, `?x` or `[.]x` fits a
   hidden name, but `.*` does. Points elsewhere in a name are ordinary characters.

## Whole segments

9. A segment that is exactly `**` fits any number of whole names, also none: `a/**/b` fits `a/b`,
   `a/x/b` and `a/x/y/b`. As the last segment of the pattern it fits one or more names: `a/**` fits
   `a/x` and `a/x/y`, but not `a`.
10. `**` never fits a hidden name: `**/b` does not fit `.x/b`.
11. In every other segment several `*` in a row mean the same as one: `a**`, `***`.

## Braces

12. `{one,two}` stands for each of the texts between the commas. A pattern with braces fits when
    at least one of the patterns fits that arise when each pair of braces is replaced by one of
    its texts. The rules above apply to the patterns that arise.
13. The texts can be empty, can have `/`, wildcards and classes in them, and can have braces
    again. `{a}` is the same as `a`, and `{}` is the same as nothing.
14. A `{` that is never closed and a `}` without a `{` are errors. `\{`, `\}` and `\,` are ordinary
    characters.
15. A pattern with an empty segment is an error: `a//b`, `/a`, `a/` and the empty pattern. This
    applies to the patterns that arise from braces, and one bad one is enough: `{a,}` is an
    error, `{a/,}b` is not.

| Pattern | Fits | Does not fit |
| - | - | - |
| `*.py` | `a.py` | `x/a.py`, `.py`, `a.pyc` |
| `src/**/*.{py,pyi}` | `src/a.py`, `src/x/y/a.pyi` | `a.py`, `src/.x/a.py` |
| `[!a-c]?` | `dx` | `ax`, `d` |
| `**` | `a`, `a/b` | `.a`, `a/.b` |
| `{,old/}notes` | `notes`, `old/notes` | `older/notes` |
