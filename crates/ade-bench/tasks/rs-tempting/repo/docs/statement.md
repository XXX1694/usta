# The yearly statement

The statement of a flat has these lines:

- the costs by `area`, by `persons` and by `flat`: what was booked on the flat with
  this key, reversals included. A reversal has the key of the posting it reverses.
- the total of the three
- what the flat has paid
- what is due: the total minus what was paid. A negative amount is paid back.
- the new monthly prepayment: one twelfth of the total, rounded up to a whole euro.
  A total of 1200.00 gives 100.00, a total of 1200.01 gives 101.00. When the total
  is 0.00 or negative, the new prepayment is 0.00.
