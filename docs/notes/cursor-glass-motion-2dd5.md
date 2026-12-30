# cursor/glass-motion-2dd5

B-47, first pass: give back height the strip took, then motion.

## Changelog

- Island heads inside a column are `size::ISLAND_HEAD` 46; the strip stays `size::HEAD` 52. `column_head` draws the island height; `strip_head` draws the strip.
- The least window is 880 by 678 (`layout::WINDOW_MIN_HEIGHT`). The strip still costs forty-four over the old edge of eight; six come back from the shorter heads, so the least window sits six under 684.
- `look::one_strip_stands…` holds the shorter heads; `theme::least_window` holds the tokens; `first_chat`, `window_asks`, `editor_merge_layout` and the narrow strip menus use 678.
- A working pill runs its own sign (`signal::own_running`); Reduce motion leaves it still. Held by `strip_pills::a_working_pill_runs_its_sign_until_motion_is_reduced` and `strip::the_strip_at_rest_asks_for_no_frames_when_motion_is_reduced`.

## Progress

- **Done.** Heads of the islands are 46; least window 678 (< 684). Strip unchanged. Working pill runs its sign with Reduce motion held.
- **Already in the tree from earlier steps:** pill plate glides (`strip/pills.rs` + `motion::Plate`), tab underline glides (`segmented/underline.rs`), panel island opens with `shell/slide.rs` `Edge`.
- **Still owed:** island leave as an island (not the opaque leftover), Home cards travel between lanes, pills slide to a new place, Reduce-motion test on each new motion, films last.
- Full return to 640 would need heads far below the mock (~46). Six of forty-four is what the mock allows while keeping the same content room the strip raised for.

## Design

- **Two head heights.** `size::HEAD` 52 is the strip and every clearance under it (toasts, projects list, living-code skip, demo foot). `size::ISLAND_HEAD` 46 is the session head, the panel tabs, page heads inside an island, the running head over a scrolled page, and the workline's axis.
- **Least window.** 678 = 640 + (52 − 8) − (52 − 46): strip replaces the old eight of edge above the islands, shorter heads return six.
- **Motion.** Flat travellers only; no glow. Reduce motion leaves every new motion at its end place in one frame. Proof is a test per motion before any film.
