use ade_ui::ids;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Hsla, Modifiers, ScaledPixels, TestAppContext, VisualTestContext, point, px};

use crate::support::agent::permission;
use crate::support::island;
use crate::support::keys::press;
use crate::support::pointer::{bounds, carry, click_twice};
use crate::support::wakeups::{let_cards_rest, pass};
use crate::two_sessions::{STANDS, side_by_side};

fn has_a_bright_line(id: &'static str, cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| {
        let ink = cx.theme().foreground;
        let is_ink = |shown: Hsla| (shown.l - ink.l).abs() < 1e-3 && shown.a > 0.99;
        let column = window.find(id).bounds().scale(window.scale_factor());
        let painted = window.painted_quads().into_iter();
        let mut lines = painted.filter(|quad| {
            let same = |one: ScaledPixels, other: ScaledPixels| (one.0 - other.0).abs() < 1.5;
            let (size, whole) = (quad.bounds.size, column.size);
            size.height.0 <= 2. * window.scale_factor()
                && same(quad.bounds.origin.x, column.origin.x)
                && same(size.width, whole.width)
        });
        lines.any(|quad| quad.background.as_solid().is_some_and(is_ink))
    })
}

#[gpui_kit::test]
fn the_active_column_is_told_by_its_line_within_120_ms(cx: &mut TestAppContext) {
    let desk = side_by_side(cx);
    assert!(has_a_bright_line(ids::CHAT_FRONT, desk.cx));
    assert!(!has_a_bright_line(ids::CHAT_BESIDE, desk.cx));
    press(desk.cx, "cmd-alt-right");
    pass(1, desk.cx);
    assert!(!has_a_bright_line(ids::CHAT_FRONT, desk.cx), "it comes");
    pass(8, desk.cx);
    assert!(has_a_bright_line(ids::CHAT_FRONT, desk.cx));
    assert!(!has_a_bright_line(ids::CHAT_BESIDE, desk.cx));
}

#[gpui_kit::test]
fn a_row_carried_to_the_right_half_of_the_chat_opens_there(cx: &mut TestAppContext) {
    let mut desk = side_by_side(cx);
    let (splits, table) = (Some(desk.splits.id), desk.table.id);
    press(desk.cx, "cmd-alt-right");
    press(desk.cx, "cmd-shift-\\");
    pass(STANDS, desk.cx);
    assert_eq!(desk.stand(), (splits, None));
    let row = bounds(desk.cx, ids::pill(table)).unwrap();
    let head = bounds(desk.cx, ids::SESSION_HEAD).unwrap();
    let middle = head.bottom() + px(260.);
    let left = point(head.left() + head.size.width * 0.25, middle);
    carry(desk.cx, row.center(), left);
    pass(STANDS, desk.cx);
    assert_eq!(desk.stand(), (splits, None), "the left half takes nothing");

    let right = point(head.right() - head.size.width * 0.2, middle);
    carry(desk.cx, row.center(), right);
    pass(STANDS, desk.cx);
    assert_eq!(desk.stand(), (splits, Some(table)));
    assert!(
        !desk.has(ids::CHAT_LANDING),
        "the outline goes with the row"
    );
}

#[gpui_kit::test]
fn the_border_goes_with_the_pointer_and_two_clicks_share_evenly(cx: &mut TestAppContext) {
    let mut desk = side_by_side(cx);
    let border = bounds(desk.cx, ids::CHAT_BORDER).unwrap().center();
    carry(desk.cx, border, border + point(px(100.), px(0.)));
    pass(STANDS, desk.cx);
    let (left, right) = (desk.width(ids::CHAT_FRONT), desk.width(ids::CHAT_BESIDE));
    let both = 960. - island::at_the_side(1440.);
    assert!(
        (left - (both - 440.)).abs() < 1. && (left + right - both).abs() < 1.,
        "beside the panel the other chat is already near its least: {left}, {right}"
    );
    let far = border - point(px(900.), px(0.));
    let border = bounds(desk.cx, ids::CHAT_BORDER).unwrap().center();
    carry(desk.cx, border, far);
    pass(STANDS, desk.cx);
    assert_eq!(desk.width(ids::CHAT_FRONT), 440., "never narrower");

    let border = bounds(desk.cx, ids::CHAT_BORDER).unwrap().center();
    click_twice(desk.cx, border);
    pass(STANDS, desk.cx);
    assert_eq!(desk.width(ids::CHAT_FRONT), both / 2.);
}

#[gpui_kit::test]
fn a_card_in_the_quiet_column_is_answered_by_the_second_click(cx: &mut TestAppContext) {
    let desk = side_by_side(cx);
    let table = desk.table.id;
    permission(&desk.shell, table, desk.cx);
    let_cards_rest(desk.cx);
    let card = desk.cockpit.read_with(desk.cx, |cockpit, _| {
        let timeline = cockpit.state().timeline(table).unwrap();
        timeline.awaiting_user().unwrap().key()
    });
    let allow = ids::permission_action(card, "allow");
    let place = bounds(desk.cx, allow.clone()).expect("the card is seen whole");
    let is_sent = |cx: &mut VisualTestContext| {
        desk.shell
            .read_with(cx, |shell, cx| shell.session().read(cx).has_replied(card))
    };
    desk.cx.simulate_click(place.center(), Modifiers::default());
    pass(STANDS, desk.cx);
    assert!(!is_sent(desk.cx), "the first click only turns to it");
    assert_eq!(desk.active(), Some(table));

    let_cards_rest(desk.cx);
    let place = bounds(desk.cx, allow).unwrap();
    desk.cx.simulate_click(place.center(), Modifiers::default());
    assert!(is_sent(desk.cx));
}
