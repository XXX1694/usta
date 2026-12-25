## Changelog

- Four small hints, each at the moment it is of use: on the first request, when another session waits, over the first change, beside the first phone an agent drives. One at a time, gone for ever once you did it or closed it. Settings shows them again.

## Progress

- R-03, `tips.rs`. Which hint is due is worked out from the state of the window (`tips::due`), the first of `Tip::ALL` that is wanted and not over; a place only asks `tips::line(tip, …)`. What is over lives in `settings.json` as `hints`. Two hints closed in a row with the cross end them all.
- Hints are shown only after `tips::begin`, which `app.rs` calls for a real window: no scene, demo, gallery or test shows them by itself.

## Design

- A hint is a line of `meta` in muted ink with a hand before it and a cross behind it, in the layout and never over it. It is neither turquoise nor amber. It comes in 160 ms and folds with the one motion.
