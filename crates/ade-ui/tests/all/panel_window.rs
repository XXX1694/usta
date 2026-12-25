use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, SessionId};
use ade_ui::cockpit::{Cockpit, PanelTab};
use ade_ui::shortcuts::PanelApart;
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{AnyWindowHandle, Entity, TestAppContext, VisualTestContext, px, size};

use crate::support::keys::{bind, press};
use crate::support::wakeups::pass;
use crate::support::{feed, frame, open, open_session, project, session};

const STANDS: usize = 40;

struct Desk {
    running: SessionId,
    other: SessionId,
}

fn an_open_panel(
    cx: &mut TestAppContext,
) -> (Entity<Shell>, Entity<Cockpit>, Desk, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let cockpit = bind(&shell, cx);
    let harbor = project("harbor_app");
    let running = session(&harbor, "Uneven splits", AgentStatus::Working);
    let other = session(&harbor, "Coupons", AgentStatus::Idle);
    let desk = Desk {
        running: running.id,
        other: other.id,
    };
    let told = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(running.clone())),
        BusEvent::Session(Arc::new(other)),
    ];
    feed(&shell, cx, told);
    open_session(&shell, cx, running.id);
    cockpit.update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx));
    frame(cx);
    (shell, cockpit, desk, cx)
}

fn turns(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.dispatch_action(Box::new(PanelApart), cx));
    pass(STANDS, cx);
}

fn panel_window(shell: &Entity<Shell>, cx: &VisualTestContext) -> Option<AnyWindowHandle> {
    shell.read_with(cx, |shell, _| shell.panel_window())
}

fn has_the_panel(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, _| window.try_find(ids::PANEL_HEAD).is_some())
}

#[gpui_kit::test]
fn the_panel_goes_to_a_window_of_its_own_and_comes_back(cx: &mut TestAppContext) {
    let (shell, cockpit, _, cx) = an_open_panel(cx);
    assert!(has_the_panel(cx));
    turns(cx);
    let window = panel_window(&shell, cx).expect("the panel has a window");
    assert!(!has_the_panel(cx), "it takes no room in the main window");
    let there = window.update(cx, |_, window, cx| {
        window.render_frame(cx);
        window.try_find(ids::PANEL_HEAD).is_some()
    });
    assert!(there.unwrap());

    press(cx, "cmd-j");
    assert!(cockpit.read_with(cx, |cockpit, _| cockpit.panel_is_apart()));
    assert!(!has_the_panel(cx), "the shortcut brings the window forward");

    turns(cx);
    assert_eq!(panel_window(&shell, cx), None);
    assert!(has_the_panel(cx));
    assert_eq!(cx.update(|_, cx| cx.windows().len()), 1);
}

fn told_in(window: AnyWindowHandle, cx: &mut VisualTestContext) -> String {
    let told = window.update(cx, |_, window, cx| {
        window.render_frame(cx);
        window.find(ids::PANEL_OF).label().map(str::to_owned)
    });
    told.unwrap().unwrap_or_default()
}

fn turns_the_pin(window: AnyWindowHandle, cx: &mut VisualTestContext) {
    window
        .update(cx, |_, window, cx| {
            window.render_frame(cx);
            window.click(ids::PANEL_STAYS, cx);
        })
        .unwrap();
    pass(STANDS, cx);
}

#[gpui_kit::test]
fn the_panel_in_its_window_stays_with_the_session_it_was_left_with(cx: &mut TestAppContext) {
    let (shell, cockpit, desk, cx) = an_open_panel(cx);
    let of_the_panel = |cx: &mut VisualTestContext| {
        cockpit.read_with(cx, |cockpit, _| {
            (cockpit.panel_session(), cockpit.selected())
        })
    };
    let (running, other) = (Some(desk.running), Some(desk.other));
    turns(cx);
    let window = panel_window(&shell, cx).expect("the panel has a window");
    assert_eq!(told_in(window, cx), "Uneven splits");
    open_session(&shell, cx, desk.other);
    assert_eq!(
        told_in(window, cx),
        "Coupons",
        "it goes with the active one"
    );

    open_session(&shell, cx, desk.running);
    turns_the_pin(window, cx);
    open_session(&shell, cx, desk.other);
    assert_eq!(of_the_panel(cx), (running, other));
    assert_eq!(told_in(window, cx), "Uneven splits");
    cockpit.update(cx, |cockpit, cx| cockpit.toggle_panel(cx));
    assert_eq!(of_the_panel(cx), (running, other), "to look is not to ask");

    cockpit.update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx));
    assert_eq!(
        of_the_panel(cx),
        (other, other),
        "who asks for more gets it"
    );
    turns_the_pin(window, cx);
    turns_the_pin(window, cx);
    assert_eq!(
        cockpit.read_with(cx, |cockpit, _| cockpit.panel_stays_with()),
        None
    );

    turns_the_pin(window, cx);
    turns(cx);
    open_session(&shell, cx, desk.running);
    assert_eq!(of_the_panel(cx), (running, running), "at home it follows");
}
