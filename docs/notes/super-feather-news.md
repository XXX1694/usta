# super/feather-news

## Changelog

- After an update Usta shows once what is new: up to three things, each with a short film.
- About Usta shows a feather for every version so far. A click or the arrows choose one and say what it brought.

## Progress

- `crates/ade-ui/src/news/`: a film is data (`clips/*.json`: shapes, keys, one clock) painted by code, no picture and nothing from the network. It plays twice and rests, a click plays it again, with Reduce motion the last picture stands at once. Words are never inside a film.
- `release_seen` in the layout file keeps it to one time. A first install has no news. Somebody who comes from a version without this field (0.6.0 or older) sees what came after 0.5.2.
- Before every release: a line in `about/versions.rs` with the tag, the day and up to three lines, and up to three films in `news/told.rs`. The line of 0.6.0 is written as `0.6.0-beta.30`; if it went out under another number, change it, or its feather is not the one people saw.

## Design

- Usta → About Usta opens the wing (720 wide), Help → Report a Problem the details as before.
- The wing has no motion. Chosen in the ink of the text, the others in `fill::idle` and `fill::off`.
