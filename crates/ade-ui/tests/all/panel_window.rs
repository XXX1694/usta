use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent};
use ade_ui::cockpit::{Cockpit, PanelTab};
use ade_ui::shortcuts::PanelApart;
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{AnyWindowHandle, Entity, TestAppContext, VisualTestContext, px, size};

use crate::support::keys::{bind, press};
use crate::support::wakeups::pass;
use crate::support::{feed, frame, open, open_session, project, session};

const STANDS: usize = 40;

fn an_open_panel(
    cx: &mut TestAppContext,
) -> (Entity<Shell>, Entity<Cockpit>, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let cockpit = bind(&shell, cx);
    let harbor = project("harbor_app");
    let running = session(&harbor, "Uneven splits", AgentStatus::Working);
    let told = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(running.clone())),
    ];
    feed(&shell, cx, told);
    open_session(&shell, cx, running.id);
    cockpit.update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx));
    frame(cx);
    (shell, cockpit, cx)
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
    let (shell, cockpit, cx) = an_open_panel(cx);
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
