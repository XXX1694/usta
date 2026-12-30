use ade_ui::cockpit::{CenterView, PanelTab};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::TestAppContext;

use super::desk;
use crate::support::keys::{has_focus, press};
use crate::support::open_session;
use crate::support::settings::click;
use crate::support::wakeups::pass;

#[gpui_kit::test]
fn each_cell_opens_its_own_place(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    click(ids::TITLE_WAITING, desk.cx);
    let shown = desk
        .cockpit
        .read_with(desk.cx, |cockpit, _| cockpit.shown_session());
    assert_eq!(shown, Some(desk.asks.id), "to the one who waits");

    open_session(&desk.shell, desk.cx, desk.chat.id);
    desk.cockpit.update(desk.cx, |cockpit, cx| {
        cockpit.show_panel(PanelTab::Preview, cx)
    });
    click(ids::BAR_CHANGES, desk.cx);
    let tab = desk
        .cockpit
        .read_with(desk.cx, |cockpit, _| cockpit.panel_tab());
    assert_eq!(tab, PanelTab::Changes);

    click(ids::STRIP_LIMITS, desk.cx);
    assert_eq!(desk.view(), CenterView::Settings);
    assert!(!desk.shows(ids::BAR_BRANCH), "no chat, no branch");
    open_session(&desk.shell, desk.cx, desk.chat.id);
    click(ids::BAR_VERSION, desk.cx);
    pass(6, desk.cx);
    let (page, chapter) = desk.cx.update(|window, _| {
        let of = |id| window.find(id).bounds();
        (of(ids::SETTINGS_SCROLL), of(ids::SETTINGS_USTA_CHAPTER))
    });
    assert!(chapter.top() < page.center().y && chapter.bottom() > page.top());
}

#[gpui_kit::test]
fn f6_leads_into_the_bar_and_escape_back(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    press(desk.cx, "cmd-l");
    let held = desk.cx.update(|window, cx| window.focused(cx));
    press(desk.cx, "f6");
    assert!(has_focus(desk.cx, ids::BAR_SETTINGS));
    press(desk.cx, "right");
    assert!(has_focus(desk.cx, ids::BAR_BRANCH));
    press(desk.cx, "end");
    assert!(has_focus(desk.cx, ids::BAR_VERSION));
    press(desk.cx, "left");
    assert!(has_focus(desk.cx, ids::BAR_AGENTS));
    press(desk.cx, "escape");
    assert_eq!(desk.cx.update(|window, cx| window.focused(cx)), held);
    press(desk.cx, "f6");
    assert!(has_focus(desk.cx, ids::BAR_AGENTS), "where it was left");
    press(desk.cx, "home");
    press(desk.cx, "enter");
    assert_eq!(desk.view(), CenterView::Settings);
}
