use crate::projects_keys::{crowd, into_the_list, listed};
use crate::support::keys::{has_focus, press};
use crate::support::pointer::bounds;
use crate::support::{cockpit, frame, open_session};
use ade_ui::ids;
use gpui_kit::{Focusable as _, TestAppContext, point, px};

#[gpui_kit::test]
fn tab_stays_in_the_open_list_and_escape_closes_it_from_anywhere_in_it(cx: &mut TestAppContext) {
    let (crowd, cx) = crowd(3, cx);
    let order = listed(&crowd.shell, cx);
    open_session(&crowd.shell, cx, order[0]);
    press(cx, "cmd-l");
    let composer = crowd
        .shell
        .read_with(cx, |shell, cx| shell.session().read(cx).composer().clone());
    into_the_list(cx);
    for pressed in 1..=9 {
        press(cx, "tab");
        frame(cx);
        frame(cx);
        let under = [ids::STRIP_HOME, ids::STRIP_PROJECTS, ids::STRIP_SEARCH];
        let left = under.into_iter().find(|door| has_focus(cx, *door));
        assert_eq!(
            left, None,
            "after {pressed} tabs the keyboard is under the list"
        );
        assert!(bounds(cx, ids::PROJECTS_POPOVER).is_some());
    }
    press(cx, "escape");
    frame(cx);
    assert!(
        bounds(cx, ids::PROJECTS_POPOVER).is_none(),
        "escape closes it"
    );
    cx.update(|window, cx| {
        assert!(
            composer.read(cx).focus_handle(cx).is_focused(window),
            "and the keyboard is where it came from"
        );
    });
}

#[gpui_kit::test]
fn a_row_carried_out_of_the_list_closes_it_and_lands_on_the_chat(cx: &mut TestAppContext) {
    let (crowd, cx) = crowd(3, cx);
    let order = listed(&crowd.shell, cx);
    open_session(&crowd.shell, cx, order[0]);
    into_the_list(cx);
    let row = bounds(cx, ids::sidebar_session(order[2])).unwrap().center();
    let head = bounds(cx, ids::SESSION_HEAD).unwrap();
    let right = point(
        head.right() - head.size.width * 0.2,
        head.bottom() + px(260.),
    );
    crate::support::pointer::carry(cx, row, right);
    frame(cx);
    frame(cx);
    assert!(
        bounds(cx, ids::PROJECTS_POPOVER).is_none(),
        "the list gives way"
    );
    let beside = cockpit(&crowd.shell, cx).read_with(cx, |view, _| view.beside_shown());
    assert_eq!(beside, Some(order[2]), "and the row lands as a pill does");
}
