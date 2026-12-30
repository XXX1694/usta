use ade_core::SessionId;
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, Pixels, TestAppContext, VisualTestContext, px, size};

use crate::support::pointer::bounds;
use crate::support::wakeups::{UNTIL_IT_STANDS, let_the_toolkit_rest, nudge, pass};
use crate::support::{cockpit, feed, frame, open, open_session, world};

fn desk(cx: &mut TestAppContext) -> (Entity<Shell>, SessionId, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    let (_, _, ready, events) = world();
    feed(&shell, cx, events);
    cx.simulate_resize(size(px(1440.), px(900.)));
    open_session(&shell, cx, ready.id);
    pass(UNTIL_IT_STANDS, cx);
    (shell, ready.id, cx)
}

fn left_of_the_chat(cx: &mut VisualTestContext) -> Pixels {
    bounds(cx, ids::COMPOSER).unwrap().left()
}

fn panel_width(cx: &mut VisualTestContext) -> Option<Pixels> {
    bounds(cx, ids::ISLAND_PANEL).map(|panel| panel.size.width)
}

fn turn(shell: &Entity<Shell>, cx: &mut VisualTestContext) {
    cockpit(shell, cx).update(cx, |cockpit, cx| cockpit.toggle_panel(cx));
    cx.run_until_parked();
}

#[gpui_kit::test]
fn the_chat_glides_to_its_new_place_and_back(cx: &mut TestAppContext) {
    let (shell, _, cx) = desk(cx);
    let before = left_of_the_chat(cx);
    turn(&shell, cx);
    frame(cx);
    let first = left_of_the_chat(cx);
    assert!((first - before).abs() < px(24.), "{before:?} {first:?}");
    pass(5, cx);
    let on_its_way = left_of_the_chat(cx);
    pass(UNTIL_IT_STANDS, cx);
    let after = left_of_the_chat(cx);
    assert!((after - before).abs() > px(60.), "it has another place");
    let between = (on_its_way - before).abs() < (after - before).abs();
    assert!(between && on_its_way != before, "{on_its_way:?}");

    turn(&shell, cx);
    pass(UNTIL_IT_STANDS, cx);
    assert_eq!(left_of_the_chat(cx), before);
}

#[gpui_kit::test]
fn a_column_that_stands_asks_for_no_frames(cx: &mut TestAppContext) {
    let (shell, _, cx) = desk(cx);
    turn(&shell, cx);
    pass(UNTIL_IT_STANDS, cx);
    let_the_toolkit_rest(cx);
    assert_eq!(nudge(cx), 0);
}

#[gpui_kit::test]
fn with_reduced_motion_a_column_is_simply_there(cx: &mut TestAppContext) {
    let (shell, _, cx) = desk(cx);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    turn(&shell, cx);
    frame(cx);
    let at_once = left_of_the_chat(cx);
    pass(UNTIL_IT_STANDS, cx);
    assert_eq!(left_of_the_chat(cx), at_once);
}

#[gpui_kit::test]
fn going_to_another_page_moves_no_column(cx: &mut TestAppContext) {
    let (shell, session, cx) = desk(cx);
    cockpit(&shell, cx).update(cx, |cockpit, cx| cockpit.show_home(cx));
    pass(UNTIL_IT_STANDS, cx);
    open_session(&shell, cx, session);
    let first = left_of_the_chat(cx);
    pass(UNTIL_IT_STANDS, cx);
    assert_eq!(left_of_the_chat(cx), first);
}

#[gpui_kit::test]
fn a_column_goes_on_by_itself_from_its_first_frame(cx: &mut TestAppContext) {
    let (shell, _, cx) = desk(cx);
    let_the_toolkit_rest(cx);
    turn(&shell, cx);
    cx.update(|window, cx| window.render_frame(cx));
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert!(asked > 0, "it asks for its second frame itself");
}

#[gpui_kit::test]
fn the_panel_island_grows_as_it_opens_and_shrinks_as_it_leaves(cx: &mut TestAppContext) {
    let (shell, _, cx) = desk(cx);
    let open = panel_width(cx).expect("the panel stands open");
    assert!(open > px(200.), "{open:?}");
    turn(&shell, cx);
    pass(5, cx);
    let leaving = panel_width(cx).expect("the island is still there as it leaves");
    assert!(
        leaving < open && leaving > px(40.),
        "shrinking: {open:?} → {leaving:?}"
    );
    pass(8, cx);
    let on_its_way = panel_width(cx).expect("still leaving");
    assert!(
        on_its_way < leaving,
        "it keeps shrinking: {leaving:?} → {on_its_way:?}"
    );
    pass(UNTIL_IT_STANDS, cx);
    assert!(panel_width(cx).is_none(), "gone when the leave rests");

    turn(&shell, cx);
    pass(5, cx);
    let opening = panel_width(cx).expect("the island comes back");
    assert!(
        opening < open && opening > px(40.),
        "growing: {opening:?} toward {open:?}"
    );
    pass(UNTIL_IT_STANDS, cx);
    let rested = panel_width(cx).expect("open at rest");
    assert!(rested > opening, "{opening:?} → {rested:?}");
}

#[gpui_kit::test]
fn with_reduced_motion_the_panel_island_is_simply_there_or_gone(cx: &mut TestAppContext) {
    let (shell, _, cx) = desk(cx);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    turn(&shell, cx);
    frame(cx);
    assert!(
        panel_width(cx).is_none(),
        "with reduced motion a closed panel is gone at once"
    );
    turn(&shell, cx);
    frame(cx);
    let open = panel_width(cx).expect("open at once");
    pass(UNTIL_IT_STANDS, cx);
    assert_eq!(panel_width(cx), Some(open));
}
