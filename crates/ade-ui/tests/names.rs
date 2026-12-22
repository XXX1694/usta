#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, ProjectId};
use ade_ui::cockpit::{Cockpit, PanelTab};
use gpui_kit::base::test_support::snapshots;
use gpui_kit::{Context, Role, TestAppContext, VisualTestContext, px, size};
use support::agent::settle;
use support::{cockpit, command, feed, open, open_session, project, session, world};

type Go = fn(&mut Cockpit, ProjectId, &mut Context<Cockpit>);

fn nameless(cx: &mut VisualTestContext) -> Vec<String> {
    settle(cx);
    cx.update(|window, _| {
        snapshots(window)
            .into_iter()
            .filter(|found| found.role() == Some(Role::Button))
            .filter(|found| found.label().is_none_or(|label| label.trim().is_empty()))
            .filter_map(|found| found.path().last().map(|id| format!("{id:?}")))
            .collect()
    })
}

#[gpui_kit::test]
fn every_button_says_what_it_does(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (harbor, running, _, mut events) = world();
    let quiet = project("quiet_app");
    let asking = session(&harbor, "Asks", AgentStatus::NeedsYou);
    events.extend([
        BusEvent::Project(Arc::new(quiet)),
        BusEvent::Session(Arc::new(asking)),
        BusEvent::Trace(Arc::new(command(&running, "ls"))),
    ]);
    feed(&shell, cx, events);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let view = cockpit(&shell, cx);
    assert_eq!(nameless(cx), Vec::<String>::new(), "Home");

    open_session(&shell, cx, running.id);
    for tab in [PanelTab::Changes, PanelTab::Preview, PanelTab::Terminal] {
        view.update(cx, |view, cx| view.show_panel(tab, cx));
        assert_eq!(nameless(cx), Vec::<String>::new(), "{tab:?}");
    }

    let id: ProjectId = harbor.id;
    let places: [(&str, Go); 2] = [
        ("the project", |view, id, cx| view.open_project(id, cx)),
        ("Settings", |view, _, cx| view.show_settings(cx)),
    ];
    for (name, go) in places {
        view.update(cx, |view, cx| go(view, id, cx));
        assert_eq!(nameless(cx), Vec::<String>::new(), "{name}");
    }
}
