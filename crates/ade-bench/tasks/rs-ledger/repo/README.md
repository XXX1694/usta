# ledger

Accounts of a small savings bank: reads them from a text file, books standing
orders, fees and interest, and writes monthly statements. No dependencies.

```
cargo test
```

| Module | What it does |
| - | - |
| `money` | amounts in whole cents, interest rates |
| `date` | calendar dates |
| `period` | the statement periods of an account |
| `account` | an account with its entries and standing orders |
| `orders` | standing orders and their due dates |
| `fees` | the tariff: account fee and overdraft interest |
| `statement` | statements, one per period |
| `import` | the text format |

## money

An amount is a whole number of cents and may be negative.

The text form is an optional `-`, the euros, a dot and exactly two digits for the
cents: `12.50`, `-0.05`. Euros may be grouped by commas in threes, all of them or
none: `1,234.56` and `1234.56` are the same amount, `12,34.56` is an error.
Amounts are printed with the commas.

Wherever a calculation gives fractions of a cent, the result is rounded to the
nearest cent. Exactly half a cent is rounded away from zero: 0.5 cents become 1
cent, -0.5 cents become -1 cent.

A rate is a percentage per year with two decimals, `11.90`. It is never negative.

## date

Dates are written `YYYY-MM-DD`. The calendar is the Gregorian one: a year is a
leap year when it is divisible by 4, except for years divisible by 100 that are
not divisible by 400.

## period

The life of an account is divided into periods without gaps or overlaps.

- The first period starts on the day the account was opened.
- There is one new period in every month after that. It starts on the day of the
  month on which the account was opened. If the month does not have that day, the
  period starts on the last day of the month.
- A period ends on the day before the next one starts.

An account opened on 31 January 2023 has periods that start on 28 February,
31 March, 30 April and 31 May 2023. An account opened on 30 April has periods
that start on 30 May and 30 June.

`periods_until(opened, until)` lists the periods that have ended by the day
`until`, that day included.

## orders

A standing order pays a fixed amount `monthly`, `quarterly` or `yearly`: every
month, every third month or every twelfth month, counted from the month of its
first payment. A payment is due on the day of the month of the first payment. If
the month does not have that day, the payment is due on the last day of the month.

An order may have an end. A payment that is due on the day of the end is still
made, later ones are not.

`due_between(from, to)` lists the due dates from `from` to `to`, both included.

## fees

Fee and interest are booked on the last day of the period, first the fee, then
the interest. Both are calculated from the balances at the end of every day of
the period, before the fee and the interest of that period.

- The account fee is waived when the balance is at or above the free limit at the
  end of every day of the period.
- Overdraft interest: the negative end-of-day balances of the period are added up,
  multiplied by the rate and divided by 365, in leap years too. The result is
  rounded once, at the end.

A charge of 0.00 is not booked.

## statement

`statements(account, until)` writes one statement for every period that has ended
by `until`, numbered from 1. The opening balance of the first is 0.00, the opening
balance of every other is the closing balance of the one before.

Lines are sorted by date. On the same day entries come first, then standing
orders, each in the order of the file, then fee and interest.

## import

One record per line, fields separated by `|`, spaces around fields ignored. Empty
lines and lines that start with `#` are skipped.

```
account | <id> | <opened> | <holder>
tariff  | <id> | <monthly fee> | <free limit> | <overdraft rate>
entry   | <id> | <date> | <amount> | <text>
order   | <id> | <first payment> | <rhythm> | <amount> | <text>
order   | <id> | <first payment>..<end> | <rhythm> | <amount> | <text>
```

An account must be opened before it is used, and nothing on it may be dated before
the opening. The first bad record stops the import with its line number and the
reason.
