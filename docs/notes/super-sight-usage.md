## Changelog

- Settings has Usage: where the money of the last 7 or 30 days went, by project, model and session. It is an estimate in API prices.

## Progress

- The store keeps what each session adds to its cost, by day and model (`spending`, `spending_totals`, schema 14). It counts from the day of the update on: what an older session cost before is not known by day. A deleted session leaves only its sum.
- The parts always make the whole to the cent, what is not shown or not known any more is "Other".
