use std::time::Duration;

use ade_ui::cockpit::Chapter;
use ade_ui::ids;
use ade_words as say;
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{TestAppContext, px, size};

use crate::support::keys::{bind, press};
use crate::support::settings::click;
use crate::support::wakeups::pass;
use crate::support::{frame, open};

const UNTIL_IT_SHOWS: Duration = Duration::from_secs(2);
const ONE_LINE: f32 = 30.;

#[gpui_kit::test]
fn a_long_hint_is_told_in_lines_inside_the_least_window(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    let window_is = size(px(880.), px(678.));
    cx.simulate_resize(window_is);
    press(cx, "cmd-,");
    pass(3, cx);
    click(Chapter::ClaudeCode.way(), cx);
    pass(4, cx);
    let row = ids::setting_name("Allow device tools");
    cx.update(|window, cx| window.hover(row, cx));
    frame(cx);
    cx.executor().advance_clock(UNTIL_IT_SHOWS);
    cx.run_until_parked();
    frame(cx);
    let whole = say::settings::device_tools_told();
    let told = cx.update(|window, _| {
        let all = texts(window).into_iter();
        let mut own = all.filter(|text| text.text() == whole);
        own.next().map(|text| text.bounds())
    });
    let told = told.expect("the hint is shown");
    assert!(
        told.left() >= px(0.) && told.right() <= window_is.width,
        "{told:?}"
    );
    assert!(told.bottom() <= window_is.height, "{told:?}");
    assert!(told.size.height > px(ONE_LINE), "in lines: {told:?}");
}
