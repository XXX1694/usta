# super/feather-look

## Changelog

- Every version has a feather of its own, drawn from its number. It falls into its row once, fills while the version comes and breaks when something goes wrong.
- With the sidebar hidden the feather stands beside its button.
- A restart folds the window into the feather, and the new version opens out of it.

## Progress

- `crates/ade-ui/src/feather/`: `seed.rs` turns the tag into traits (FNV-1a 64, SplitMix64, never `DefaultHasher`, whose result may change with Rust), `shape.rs` into outlines, `mod.rs` paints them. The numbers are held against those of the drawing program (`0.6.0`: seed `cbb2b5b0f058b1c9`, 11 barbs, slope 0.165656). Two builds in a row never share a pattern.
- Differs from the drawing program: a side with two notches shows both, the program lost the first.
- `release/flight.rs`: the fall is a function of the time that passed and is tested against its table (2 pt, 2 degrees). `release_flown` in the layout file keeps it to one fall for a version.
- `release/frame.rs`: only the edges move, the content stands. The new window begins with the first picture it draws, not with the start of the program, and only when the update has just put it in place.
- With Reduce motion nothing falls, folds or waves; the share of the download still shows.

## Design

- `FALL` is the one motion outside the common spring, 1.2 s, once for a version.
- The feather uses the ink of the text and `fill::idle`, what is not here yet the outline of a drawing (`drawn.edge`). Neither turquoise nor amber.
