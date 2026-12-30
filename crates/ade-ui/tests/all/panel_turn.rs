use ade_ui::cockpit::PanelTab;
use ade_ui::{Shell, ids, prefs};
use gpui_kit::{Entity, Pixels, TestAppContext, VisualTestContext, px};

use crate::support::keys::{bind, press};
use crate::support::pointer::bounds;
use crate::support::review::{Desk, desk};
use crate::support::wakeups::pass;
use crate::support::{frame, open};

const SETTLED: usize = 90;
const HALF_WAY: usize = 3;
const ARRIVED: usize = 11;
const WAY: Pixels = px(8.);

fn at_rest(cx: &mut TestAppContext) -> (Entity<Shell>, Desk, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.edit(cx);
    pass(SETTLED, cx);
    (shell, desk, cx)
}

fn show(desk: &Desk, tab: PanelTab, cx: &mut VisualTestContext) {
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.show_panel(tab, cx));
    frame(cx);
}

fn left(cx: &mut VisualTestContext) -> Pixels {
    bounds(cx, ids::PANEL_BODY).expect("a body").origin.x
}

#[gpui_kit::test]
fn a_tab_comes_from_the_side_of_its_word_and_rests(cx: &mut TestAppContext) {
    let (_shell, desk, cx) = at_rest(cx);
    let rest = left(cx);

    show(&desk, PanelTab::Terminal, cx);
    assert_eq!(left(cx) - rest, WAY, "from the right, where its word is");
    pass(HALF_WAY, cx);
    let on_its_way = left(cx) - rest;
    assert!(on_its_way > px(0.) && on_its_way < WAY / 2., "{on_its_way}");
    pass(ARRIVED - HALF_WAY, cx);
    assert_eq!(left(cx), rest);
    pass(SETTLED, cx);
    assert_eq!(pass(SETTLED, cx), 0, "a tab that stands asks for no frames");

    show(&desk, PanelTab::Changes, cx);
    assert_eq!(rest - left(cx), WAY, "and back from the left");
    pass(ARRIVED, cx);
    assert_eq!(left(cx), rest);
}

#[gpui_kit::test]
fn a_second_tab_half_way_does_not_start_over(cx: &mut TestAppContext) {
    let (_shell, desk, cx) = at_rest(cx);
    let rest = left(cx);
    show(&desk, PanelTab::Terminal, cx);
    pass(HALF_WAY, cx);
    let reached = left(cx) - rest;
    show(&desk, PanelTab::Changes, cx);
    let turned = rest - left(cx);
    assert!(turned > px(0.), "it comes from the other side now");
    assert!(
        turned <= reached + px(0.01),
        "no farther than it was: {turned}"
    );
    pass(ARRIVED, cx);
    assert_eq!(left(cx), rest);
}

#[gpui_kit::test]
fn from_the_keyboard_a_tab_is_simply_there(cx: &mut TestAppContext) {
    let (shell, desk, cx) = at_rest(cx);
    bind(&shell, cx);
    let rest = left(cx);
    show(&desk, PanelTab::Terminal, cx);
    pass(ARRIVED, cx);
    press(cx, "cmd-shift-g");
    assert_eq!(
        desk.cockpit.read_with(cx, |cockpit, _| cockpit.panel_tab()),
        PanelTab::Changes
    );
    assert_eq!(left(cx), rest, "a key moves nothing");
    for _ in 0..ARRIVED {
        pass(1, cx);
        assert_eq!(left(cx), rest);
    }
}

#[gpui_kit::test]
fn with_reduced_motion_a_tab_is_simply_there(cx: &mut TestAppContext) {
    let (_shell, desk, cx) = at_rest(cx);
    let rest = left(cx);
    cx.update(|_, cx| prefs::change(cx, |prefs| prefs.reduce_motion = Some(true)));
    frame(cx);
    show(&desk, PanelTab::Terminal, cx);
    assert_eq!(left(cx), rest);
}
