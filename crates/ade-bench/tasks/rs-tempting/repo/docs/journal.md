# The journal

One record per line, fields separated by `|`, spaces around fields ignored, empty
lines skipped. The records are carried out from top to bottom.

```
flat    | <name> | <area in square metres> | <persons>
persons | <name> | <persons>
bill    | <text> | <key> | <amount>
reverse | <number of the posting>
paid    | <name> | <amount>
```

`flat` adds a flat at the end of the register. `persons` changes the number of
persons of a flat for all later bills. `bill` and `reverse` create postings,
numbered from 1 in the order in which they appear. `paid` records a payment of a
flat.

An amount is written with a dot and two digits for the cents, `1240.55`, and may
be negative. Area and number of persons are whole numbers, 0 included.

The first record that cannot be carried out stops the reading with its line number
and the reason.
