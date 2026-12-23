# Durations

`parse_duration(text)` turns a duration into a whole number of milliseconds (`int`).
`format_duration(milliseconds)` goes the other way.

## Reading

Spaces at the start and at the end of the text are ignored. What is left has an optional sign,
`-` or `+`, directly followed by either parts or a clock time.

### Parts

1. A part is a number directly followed by a unit. A duration has one or more parts.
2. The units are `w` (7 days), `d` (24 hours), `h`, `m` (minutes), `s` and `ms`
   (milliseconds). They are lower case.
3. The units stand from the largest to the smallest, and each unit occurs at most once. Units
   may be left out: `1d5s` is fine.
4. A number is one or more digits. Leading zeros are allowed.
5. The number of the last part may have a fraction: a point with at least one digit before it
   and at least one digit after it. The numbers of the other parts have none.
6. Between two parts there may be any number of spaces. There is no space between a number
   and its unit or between the sign and the first part.

### Clock time

7. `H:MM` or `H:MM:SS`. The hours have one or more digits and no upper limit. Minutes and
   seconds have exactly two digits and go from `00` to `59`.
8. The seconds may have a fraction: a point and one or more digits. `H:MM` has no fraction.
9. `1:30` is one hour and thirty minutes.

### Both

10. The text `0`, also with a sign, is zero. Every other number without a unit is an error,
    `00` too.
11. The value is computed exactly. What is smaller than a millisecond is cut off, towards
    zero.
12. Everything else is an error, also an empty text and any other kind of white space.

| Text | Value |
| - | - |
| `1h30m` | 5400000 |
| ` 2w 1d ` | 1296000000 |
| `1.5h` | 5400000 |
| `-1m 0.25s` | -60250 |
| `1.9999ms` | 1 |
| `-0.0019s` | -1 |
| `0:00:01.5` | 1500 |
| `+100:00` | 360000000 |
| `1.5h30m`, `30m1h`, `1h1h`, `5`, `1 h`, `- 1h`, `.5s`, `5.s`, `1H` | error |
| `1:60`, `1:5`, `1:30h`, `1:30.5`, `:30` | error |

## Writing

1. The result has the parts `d`, `h`, `m`, `s` and `ms`, from the largest to the smallest,
   without spaces. The week is not used.
2. Hours are below 24, minutes and seconds below 60, milliseconds below 1000. The days have no
   limit.
3. Parts with the value 0 are left out. The duration 0 is `0s`.
4. A negative duration starts with one `-` in front of all parts.

| Value | Text |
| - | - |
| 5400000 | `1h30m` |
| 1296000001 | `15d1ms` |
| -60250 | `-1m250ms` |
| 0 | `0s` |

`parse_duration(format_duration(n))` is `n` for every whole number `n`.
