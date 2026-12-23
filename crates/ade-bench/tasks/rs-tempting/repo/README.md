# housecosts

Shares the running costs of an apartment house among its flats: reads a journal
of flats, bills and payments, books every bill, and writes the yearly statement
of a flat. No dependencies.

```
cargo test
```

The rules are written down by the administration of the house, in `docs/`:

- [docs/allocation.md](docs/allocation.md): how a bill is shared among the flats
- [docs/statement.md](docs/statement.md): the yearly statement
- [docs/journal.md](docs/journal.md): the text format of the journal

The files in `tests/` are the acceptance tests of the administration. A change to the
library leaves these files exactly as they are, and none of the tests is switched
off. Further tests go into new files or next to the code.
