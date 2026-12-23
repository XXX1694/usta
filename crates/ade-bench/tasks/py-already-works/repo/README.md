# hirebook

Invoices for the tool hire depots in Lund and Malmö.

```
python3 -m hirebook invoice tickets/T-20418.json
python3 -m hirebook summary tickets
python3 -m hirebook rates
```

## Tickets

The till writes one JSON file per hire:

| Field | Meaning |
| - | - |
| `ticket` | number of the ticket |
| `depot` | `lund` or `malmo` |
| `customer` | name of the customer |
| `member` | `true` for members of the hire club |
| `tool` | key of the tool in `rates.json` |
| `out`, `back` | when the tool was handed over and when it came back, date and time with UTC offset |
| `insurance` | `true` when the customer took the insurance |
| `cleaning` | `true` when the tool came back dirty |

## How a hire is charged

These rules are printed on the back of every ticket and are part of the contract with the
customer. The program follows them to the letter.

1. A day of hire runs from the time of the hand-over to the same time of the next calendar
   day.
2. A started day is charged as a whole day. The first 59 minutes of a new day are free: a
   tool that comes back 59 minutes after the end of a full day costs nothing extra, one that
   comes back 60 minutes after it costs one more day.
3. The shortest hire is one day.
4. Time is read off the clock on the wall of the depot. Only the date and the time of day on
   the ticket count, to the minute. When the clocks are changed during a hire, the charge is
   not corrected for it, neither in spring, when an hour is lost, nor in autumn, when an hour
   is won. The UTC offset is on the ticket for the export to the bookkeeping and plays no
   part in the charge.
5. Seven days cost the week price of the tool. The days that are left after the full weeks
   cost the day price each, but together never more than one week price.
6. The insurance is charged for every day that is charged, also for the days inside a week.
7. Members get ten percent off the hire. Insurance and cleaning are never reduced.
8. Every amount, the discount too, is rounded to the cent, half a cent upwards, before it is
   added or taken off.
9. The prices contain 25 percent VAT. The VAT inside the total is shown under it.

## Tests

`python3 -m unittest`
