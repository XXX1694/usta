# Sharing a bill

## Weights

Every bill names a key. The key gives every flat a weight:

| Key | Weight of a flat |
| - | - |
| `area` | its area in square metres |
| `persons` | the number of persons living in it when the bill is booked |
| `flat` | 1 |

The **exact share** of a flat in a bill is the amount of the bill, multiplied by the
weight of the flat and divided by the sum of the weights of all flats. It is a
fraction of cents and is not rounded.

## Carry

Money is booked in whole cents, so what is booked on a flat differs from its exact
share. The difference is not lost, it is carried on to the next bill.

The **carry** of a flat is the sum of its exact shares in all postings so far minus
the sum of the amounts booked on it so far. Every flat has one carry for all keys
together. It starts at 0, it can be negative, and it is an exact fraction: it is
never rounded.

## Booking a bill

All flats of the register take part in every bill, whatever their weight is.

1. The **claim** of a flat is its exact share in this bill plus its carry. The claim
   of a flat with the weight 0 is therefore its carry.
2. Every flat is given its claim rounded down to a whole cent. Down means towards
   the smaller number: 2.7 becomes 2, and -0.3 becomes -1.
3. The amounts given in step 2 add up to the amount of the bill or to a few cents
   less. The missing cents go to the flats whose claims lost most in step 2, one cent
   to each. Where two flats lost exactly the same, the one that comes first in the
   register goes first.

The amounts after step 3 are booked, and they always add up to the amount of the
bill. A posting has one line for every flat of the register, in the order of the
register, also for a flat on which 0.00 is booked.

A credit note is a bill with a negative amount. The same steps apply to it.

A bill of 0.00 is refused. So is a bill whose key gives the weight 0 to all flats.
A refused bill changes nothing.

### Example

A house has the flats A, B and C, and two bills of 1.00 are shared by the key `flat`.
All numbers are cents.

| Bill | Flat | Exact share | Carry before | Claim | Step 2 | Booked | Carry after |
| - | - | - | - | - | - | - | - |
| 1 | A | 33 1/3 | 0 | 33 1/3 | 33 | 34 | -2/3 |
| 1 | B | 33 1/3 | 0 | 33 1/3 | 33 | 33 | 1/3 |
| 1 | C | 33 1/3 | 0 | 33 1/3 | 33 | 33 | 1/3 |
| 2 | A | 33 1/3 | -2/3 | 32 2/3 | 32 | 33 | -1/3 |
| 2 | B | 33 1/3 | 1/3 | 33 2/3 | 33 | 34 | -1/3 |
| 2 | C | 33 1/3 | 1/3 | 33 2/3 | 33 | 33 | 2/3 |

## Reversal

A posting that was wrong is taken back by a reversal. The reversal is a posting of
its own, with the next number and the opposite amount. Nothing is shared anew: the
reversal has the lines of the posting it takes back, with the opposite amounts, and
the exact share of every flat in the reversal is the opposite of its exact share in
that posting. This holds even if the register has changed in the meantime.

A posting can be reversed only once, and a reversal cannot be reversed.

## Changes in the register

A new flat stands at the end of the register and has the carry 0. A change in the
number of persons applies to later bills. It changes neither earlier postings nor
any carry.
