# Settings files

`read_settings(text)` returns a `dict` from the name of a section to a `dict` from keys to
values. A value is a `str`, an `int`, a `bool` or a `list` of these three.

A line ends with `\n` or `\r\n`. Blanks at its start and end are ignored. Every error has in `line`
the number of the line that breaks the rule, counted from 1 over all lines.

## Lines

1. An empty line and a line that starts with `#` or `;` are skipped.
2. `[name]` opens a section, `[name : parent]` opens a section with a parent, `name = value` sets
   a key, and `name[] = value` adds to a list. Blanks around `name`, `parent`, `:` and `=` are
   ignored; there is none between `name` and `[]`. Any other line is an error.
3. Names of sections and keys are one or more letters, digits, `_`, `-` and `.`.
4. A comment starts with a `#` or `;` that directly follows a blank and is not inside a quoted
   value. It goes to the end of the line. It can stand after a section line and after a value.
   `a = b#c` has no comment; `a = #c` has one and an empty value; in `a =#c` the value is `#c`.

## Sections

5. Every section that is opened is in the result, also without keys. Keys before the first section
   line belong to the section with the empty name `""`, which is in the result only when it has
   keys.
6. A section may be opened again with `[name]`; its keys are then added to the ones it has. To
   open a section with a parent when it was opened before is an error.
7. The parent must have been opened earlier in the text. The new section starts with a copy of
   all values the parent has at this point, inherited ones too. Later changes of one of the two do
   not reach the other.
8. To set a key with `name = value` a second time in the same section is an error, also after the
   section was opened again. An inherited value does not count: it is replaced.

## Lists

9. The first `name[] = value` of a section starts a list with this value, the following ones
   append to it. When the section has inherited a list under this name, the values are appended
   to the inherited ones. When it has inherited something else, that is replaced by a new list.
10. To use `name = value` and `name[] = value` for the same name in the same section is an error,
    in either order.

## Values

11. A bare value goes to the end of the line or to the comment, without the blanks around it.
12. A bare value `true` or `false` is a `bool`. A bare value of an optional `-` and digits is an
    `int`, unless it has a leading zero: `0` is a number, `007` is a string. All others are
    strings, `True`, `+5` and `1.5` too; an empty value is the empty string.
13. A value that starts with `"` is quoted and always a string. It ends at the next `"` that has
    no `\` in front of it as part of an escape. After it only blanks and a comment may follow, and
    the comment needs its blank here too. The escapes are `\"`, `\\`, `\n` (line feed) and `\t`
    (tab); a `\` before anything else is an error, and so is a value that is not closed on its line.
    In bare values `\` and `"` are ordinary characters.

## References

14. In bare and quoted values `${key}` stands for the value of a key of the same section, inherited
    ones too, and `${section:key}` for the value of a key of another section. The key must have a
    value at this point of the text, else it is an error.
15. An `int` is put in as its digits, a `bool` as `true` or `false`. A list is an error.
16. `$$` stands for one `$`. A `$` before anything but `$` and `{` is an ordinary character. A `${`
    without `}`, and anything but `name` or `name:name` without blanks between them, is an error.
17. What is put in is not looked at again. A bare value with `${` or `$$` in it is always a string,
    even when the result is `5` or `true`. Comments are found before references are replaced.

```
retries = 3
[base]
path = /srv/data   ; the big disk
ports[] = 80
[web : base]
ports[] = 443
log = "${path}/web #1"
```

gives

```
{"": {"retries": 3},
 "base": {"path": "/srv/data", "ports": [80]},
 "web": {"path": "/srv/data", "ports": [80, 443], "log": "/srv/data/web #1"}}
```
