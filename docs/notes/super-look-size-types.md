## Design system

- A token that belongs to the text is a `Size` now (`crates/ade-ui/src/tokens/scale.rs`), not `Pixels`: the letters, the heights of lines and rows, icons, the widths that hold words. `at(32.)` makes one, among the tokens only (`sizes::a_size_of_the_text_is_made_among_the_tokens_only`). Spacing, radii, hairlines, the head of the window, devices and drawings stay `Pixels`.
- Every method of style takes a `Size` as it took `Pixels`: `.h(size::ROW)` is written as before. Arithmetic with `Pixels` works and gives `Pixels`. Where a function wants `Pixels`, write `size::ROW.px()`; where it wants a number, `team::ROW.points()`.
- Nothing changes on the screen yet: the scale is 1. The choice of the size comes in the next branch.
- Not `Rems`, as the plan had it: 176 places count with these sizes, and `Rems` give their pixels only to one who holds the window. A `Size` knows the scale of its thread, so the arithmetic stays as it was written.
