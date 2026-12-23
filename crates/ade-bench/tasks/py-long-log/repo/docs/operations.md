# The platform and its log

## The file

- One line is one event. The lines stand in the order in which they arrived at the
  collector. A host can deliver late, so a line may stand a few seconds after lines with a
  later timestamp.
- The collector may deliver a line twice.
- Every component writes `date time component host level text` in local time. Only the
  database writes in UTC, in the form `2026-03-12T07:00:00.000Z db main level text`. Local
  time on this day is UTC plus two hours.

## Components

| Component | What it does |
| - | - |
| `gateway` | receives every request of the shop and passes it on |
| `orders` | carts, quotes, checkout; three hosts share up to 64 database sessions |
| `payments` | talks to the card acquirer, tries up to three times. Ids that start with `pre-` are card checks without an order |
| `db` | the one database |
| `scheduler` | puts jobs into the queue |
| `stock-worker` | four hosts, `wrk-1` to `wrk-4`; each runs one job at a time |
| `settings` | publishes revisions of the settings |
| `search`, `cache`, `mailer` | what their names say |

## Requests

The gateway writes one `access` line per answer, with the time of the answer. A client that
repeats a request keeps its id; the gateway then adds `attempt=2`, `attempt=3` and so on.

A checkout is `POST /v1/checkout`. It reserves the goods in the table `stock_items` and
updates the warehouse sums in `stock_totals`, both in one transaction. When it cannot get a
lock within 5000 ms the database cancels it. `orders` answers 503 when the goods cannot be
reserved or when no database session is free.

## Database

- A transaction keeps its locks until it ends.
- `A waits for B on <table>` means: transaction A needs a lock that B holds, or that B is
  waiting for ahead of A. The line is written once per wait, after 1000 ms.
- Transactions of the stock workers get a `begin` and a `commit` line. Transactions of other
  components show up only when they wait or are cancelled.
- Transactions of jobs have no lock timeout.
- A read-only transaction takes no locks.
- A worker keeps its database session from its start to its stop and runs all its jobs in it.

## Settings

- A revision holds all settings. Its `published` line names only what changed against the
  revision before it.
- A stock worker reads the settings when it starts, and again when a revision changes one of
  its own settings (`recount.*`, `delivery.*`). A worker that is running a job at that moment
  leaves the reload out and keeps the settings it has, until the next such revision or its
  next start.

| Setting | Meaning |
| - | - |
| `recount.batch_rows` | rows per transaction of a recount job. `0` means no batches: the whole warehouse in one transaction |
| `delivery.max_lines` | the longest delivery note a job accepts |
| `orders.db_sessions` | database sessions shared by the hosts of `orders` |
| `orders.quote_ttl_s` | how long a quote is valid |
| `payments.acquirer_timeout_ms`, `payments.tries` | patience with the acquirer |
| `cache.*`, `search.*`, `mailer.*` | sizes, counts and times of these components |

## Jobs

`recount` compares the stock of a warehouse with the shelf scanners and locks every row it
has compared. `delivery` books goods that came in. `export`, `price-sync` and
`low-stock-mail` only read the stock.
