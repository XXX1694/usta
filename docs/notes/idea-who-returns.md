## Changelog

- The page of the numbers says in two lines whether people come back: which part of the people of a week is there on a usual day, and which part of the people of a month in a usual week.

## Progress

- **Б-28.** Worked out from the counts of `day.txt`, `week.txt` and `month.txt` that are there already: no new file, no new request, nothing about one person. For the last week and the last month that are over, because a period that is still going has all its people and only some of its days.
- A day in its week is the people of its seven days, divided by seven and by the people of the week. A week in its month is the people counted anew by `week.txt` within the month, divided by the weeks that begin in the month (its Mondays, four or five) and by the people of the month. So who comes every day is 100 % in every month, and who comes on one day of a month is 25 %, or 20 % when the month has five Mondays. A week that spans two months belongs to the day it was counted on, so the second number is the coarser one: people who come once a week, late in the week, can read 80 % in a month with five Mondays. Both stop at 100 %, as a robot may load one file more often than another.
- A week or a month that began before the counter did is not told: "not known" stands there. With the counter of 26 December 2026 the first week comes on 4 January 2027 and the first month on 1 February.
- With a handful of people the shares jump by a lot. Read them as a direction, not as a measurement.
