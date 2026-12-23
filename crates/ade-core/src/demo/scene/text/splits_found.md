## How a split works today

A split is not stored at all. `Expense` keeps a list of people, and two places divide by its length on their own.

| Where | Today | With uneven splits |
| - | - | - |
| `Expense.people` | a list of names | a weight for every person |
| `SettleUp.balances` | rounds every share | rounds once, at the end |
| `ExpenseForm` | no choice | Equal, Shares, Amounts, Percent |

Three things to keep in mind:

- **Old expenses stay as they are.** No weights means an equal split
- `SettleUp` drops the remainder, so 100.00 for three people already loses a cent
- The API takes weights since March, see [the expenses contract](https://docs.harbor.example/api/expenses#weights)

I would store the weight, not the amount: then a corrected total splits again by itself.
