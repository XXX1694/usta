`Expense` now carries a `Split` with a weight for every person.

- Expenses without weights read as an equal split, so nothing has to migrate
- `Split.weigh` returns whole cents and leaves the remainder to the caller

Six tests cover old expenses, equal and uneven weights, and a person with no share.
