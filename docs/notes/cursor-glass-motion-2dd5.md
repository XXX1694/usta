# cursor/glass-motion-2dd5

B-47, first pass: give back height the strip took, then motion.

## Changelog

- Island heads inside a column are `size::ISLAND_HEAD` 46; the strip stays `size::HEAD` 52. `column_head` draws the island height; `strip_head` draws the strip.
- The least window is 880 by 678 (`layout::WINDOW_MIN_HEIGHT`). The strip still costs forty-four over the old edge of eight; six come back from the shorter heads, so the least window sits six under 684.
- `look::one_strip_stands…` holds the shorter heads; `theme::least_window` holds the tokens; `first_chat`, `window_asks`, `editor_merge_layout` and the narrow strip menus use 678.
- A working pill runs its sign on its own `signal::Running` entity, so the strip does not wake on every pulse step. Reduce motion leaves it still. Held by `strip_pills::a_working_pill_runs_its_sign_until_motion_is_reduced`, `strip::the_strip_at_rest_asks_for_no_frames_when_motion_is_reduced`, and `one_tick::`.
- A closing panel leaves as a rimmed island over the middle (`Moving::leaves`), not a solid sheet; the chat glides with it. Held by `slide::the_panel_island_grows_as_it_opens_and_shrinks_as_it_leaves`, `slide::the_chat_glides_to_its_new_place_and_back`, and `slide::with_reduced_motion_the_panel_island_is_simply_there_or_gone`.
- A pill that asks travels sideways to its new place (`strip/moves.rs` + horizontal `Rooms`); Reduce motion puts it there at once. Held by `strip_order::a_session_that_asks_travels_to_its_new_place_when_no_hand_is_near` and `strip_order::with_reduce_motion_a_pill_that_asks_is_at_its_new_place_at_once`.
- A Home card that changes lane travels between the lanes (`home/travel.rs`, session place without section); Reduce motion puts it in the new lane at once. Held by `home::tests::travels::a_card_that_becomes_ready_is_between_its_lanes_mid_travel` and `home::tests::travels::with_reduce_motion_a_card_that_becomes_ready_is_in_the_ready_lane_at_once`.

## Progress

- **Done.** Heads of the islands are 46; least window 678 (< 684). Strip unchanged. Working mark is its own entity; `one_tick` stays within a step. Panel leave is an island. Pills travel to a new place. Home cards travel between lanes.
- **Already in the tree from earlier steps:** pill plate glides (`strip/pills.rs` + `motion::Plate`), tab underline glides (`segmented/underline.rs`), panel island opens with `shell/slide.rs` `Edge`.
- **Still owed:** tab plate (line today), Reduce-motion test on that motion, films last.
- Full return to 640 would need heads far below the mock (~46). Six of forty-four is what the mock allows while keeping the same content room the strip raised for.

## Design

- **Two head heights.** `size::HEAD` 52 is the strip and every clearance under it (toasts, projects list, living-code skip, demo foot). `size::ISLAND_HEAD` 46 is the session head, the panel tabs, page heads inside an island, the running head over a scrolled page, and the workline's axis.
- **Least window.** 678 = 640 + (52 − 8) − (52 − 46): strip replaces the old eight of edge above the islands, shorter heads return six.
- **Panel leave.** The column is gone at once; a rimmed, opaque island (solid pane fill) shrinks over the middle on `Edge` at the open island's width, while the page glides. A beside chat still leaves as a solid sheet. Reduce motion drops or opens it in one frame.
- **Motion.** Flat travellers only; no glow. Reduce motion leaves every new motion at its end place in one frame. Proof is a test per motion before any film.

- Pill hover waits for come-in; home travel uses `home::HAIR`

## Progress

- Window-share hang: long tests no longer share the machine with short; `ask_frame` asks once per clock step so Comes/travel cannot spin `run_until_parked`; `frame` drains pending animation frames.
