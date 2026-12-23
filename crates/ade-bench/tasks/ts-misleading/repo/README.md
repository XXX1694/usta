# Tool rental

The service behind the counter of a small tool rental: who has which tool, when it is free, what it costs. It answers in JSON.

```
node src/server.ts 8080
TODAY=2026-05-11 node src/server.ts 8080
node --test
```

Node runs the TypeScript files as they are; there are no packages and no build step. `TODAY` replaces the date of today, for trying things out.

The data comes from `data/rentals.json`, which is read once at the start and never written. Bookings, extensions, returns and extras of the day live in memory.

## Rules

- A rental goes from its first to its last day, both included. A tool that comes back on one day can go out again on the next day at the earliest.
- A tool that was returned is busy until the day it came back, whatever was booked. A tool that was not returned is busy until the last booked day.
- Two rentals of one tool never share a day.
- Days are written `YYYY-MM-DD`, money is a whole number of cents.
- A `GET` never changes anything. Asked again, in whatever order and however often, it gives the same answer until a `POST` has succeeded or a new day has begun.
- A refused `POST`, one with a status of 400 or higher, changes nothing.

## Requests

| Request | Answer |
| - | - |
| `GET /tools` | all tools with `nextFree`, the first day from today on which nobody has the tool |
| `GET /calendar/:tool?month=2026-05` | every day of the month with the id of the rental that has the tool, or `null` |
| `GET /rentals` | all rentals by first day |
| `GET /rentals/:id` | one rental: `id`, `tool`, `customer`, `from`, `to`, `returnedOn`, `extras` |
| `POST /rentals` | books `tool` for `customer` `from` a day `to` a day; 201 |
| `POST /rentals/:id/extend` | moves the last day by `days` days into the future |
| `POST /rentals/:id/return` | the tool came back `on` a day |
| `POST /rentals/:id/extras` | adds a position with `text` and `cents` to the bill |
| `GET /rentals/:id/invoice` | the bill |
| `GET /overdue` | who has to be called because a tool is missing |
| `GET /reminders` | who gets a message today because the tool can be picked up tomorrow |

A request that cannot be read is answered with 400, an unknown id with 404. A booking or an extension that would run into another rental is answered with 409 and names the first day that is taken: `{"error":"saw-3 is taken on 2026-05-14"}`. Extending or returning a rental that was returned is a 409 as well.

**Invoice.** The first line is the rent: all booked days, also if the tool came back earlier. Then come the extras in the order in which they were added. If the tool came back after the last booked day, the last line is `late return, 3 days`, with one and a half times the daily price for every late day. The line is there once.

**Overdue.** A rental is on the list if the tool was not returned and more than two days have passed since the last booked day. `daysLate` counts from the last booked day: a tool due on the 6th is 5 days late on the 11th.

**Calendar.** The data file is edited by hand. If two rentals in it share a day, the calendar of that tool for that month does not guess: it answers with 500 and `{"error":"saw-3 is booked twice on 2026-05-14: r-102 and r-107"}`, naming the first such day and the rentals by first day.

## Inside

`createApp(data, today, log)` in `src/app.ts` takes the parsed data file and a function that returns today as a `Date` at midnight UTC. It returns an object with `handle(method, url, input)`, which answers with `{ status, body }`. The server in `src/server.ts` only passes requests on to it.

`src/store.ts` is the only place that keeps data.
