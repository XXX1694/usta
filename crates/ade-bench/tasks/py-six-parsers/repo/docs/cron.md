# Cron lines

`next_run(expression, after)` returns the first moment that matches the expression and is
later than `after`. Both moments are `datetime` objects without a time zone. The result is a
full minute: its seconds and microseconds are 0. A moment that matches and equals `after` is
not later, so the next one is returned.

## Fields

Five fields, separated by one or more blanks. Blanks at the start and at the end are ignored.

| Field | Values | Names |
| - | - | - |
| minute | 0 to 59 | |
| hour | 0 to 23 | |
| day of the month | 1 to 31 | |
| month | 1 to 12 | `jan` to `dec` |
| day of the week | 0 to 6, 0 is Sunday | `sun` to `sat`; `sun` is 0 |

A field is a list of one or more items, separated by commas without blanks. It matches when one
of its items matches. The items are:

| Item | Matches |
| - | - |
| `*` | every value |
| `N` | the value N |
| `A-B` | the values from A to B, both included; A must not be greater than B |
| `*/S` | every S-th value, starting with the smallest value of the field |
| `A-B/S` | every S-th value from A to B, starting with A |
| `N/S` | every S-th value from N to the greatest value of the field, starting with N |
| `L` | only in the day of the month: the last day of the month |
| `N#K` | only in the day of the week: the K-th such weekday of the month, K from 1 to 5 |

1. Numbers have one or two digits: `5` and `05` are the same, `005` is an error.
2. A name may stand wherever the table has N, A or B. Upper and lower case do not matter in
   names. `L` is upper case.
3. A step S is a number from 1 to 99. When it is greater than the range, only the first value
   matches.
4. In the day of the week `7` also means Sunday, but only as a plain `N`, in `N#K`, and as the
   B of a range: `5-7` is Friday, Saturday and Sunday. `7/2` and `7-7` are errors. `fri-sun` is
   an error too, because `sun` is 0.
5. When a month has no K-th such weekday, `N#K` does not match in that month.

## Which day

A day matches when its month matches and:

- when the day of the month and the day of the week are both exactly `*`: always;
- when exactly one of the two is exactly `*`: when the other one matches;
- otherwise: when at least one of the two matches.

`*/2` or `1-31` is not exactly `*`.

## Short forms

`@hourly` is `0 * * * *`, `@daily` is `0 0 * * *`, `@weekly` is `0 0 * * 0`, `@monthly` is
`0 0 1 * *` and `@yearly` is `0 0 1 1 *`. They are lower case, and blanks around them are ignored.

## Errors

Everything the tables and rules do not allow is an error. An expression that can never match,
such as `0 0 30 2 *`, is an error as well. An expression that matches at all does so within 50
years, so the search may stop there. Every call returns or raises within five seconds.

## Examples

| Expression | After | Result |
| - | - | - |
| `*/15 9-17 * * mon-fri` | Friday 2024-05-03 17:45 | 2024-05-06 09:00 |
| `0 0 13 * 5` | 2024-05-03 00:00 | 2024-05-10 00:00 |
| `30 6 L * *` | 2024-02-10 12:00 | 2024-02-29 06:30 |
| `0 12 * * fri#2` | 2024-05-01 00:00 | 2024-05-10 12:00 |
| `50/4 0 * * *` | 2024-05-01 00:54 | 2024-05-01 00:58 |
