#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, time};
use ade_ui::ids;
use gpui_kit::base::test_support::texts;
use gpui_kit::{TestAppContext, VisualTestContext, px, size};
use support::{cockpit, feed, open, project, session};

fn age(cx: &mut VisualTestContext) -> String {
    cx.update(|window, _| {
        let drawn = texts(window);
        let on_home = drawn
            .iter()
            .filter(|text| text.path().contains(&ids::HOME_SCROLL.into()));
        let said: Vec<&str> = on_home.map(|text| text.text()).collect();
        said.join(" ")
    })
}

#[gpui_kit::test]
fn ages_grow_on_home_when_the_sidebar_is_hidden(cx: &mut TestAppContext) {
    let start = time::now();
    time::hold(start);
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let harbor = project("harbor_app");
    let mut idle = session(&harbor, "Currency picker", AgentStatus::Idle);
    idle.updated_at = start - chrono::Duration::minutes(7);
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(harbor)),
            BusEvent::Session(Arc::new(idle)),
        ],
    );
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.toggle_sidebar(cx));
    cx.run_until_parked();
    assert!(age(cx).contains("7m"), "{}", age(cx));

    time::hold(start + chrono::Duration::minutes(2));
    cx.executor().advance_clock(Duration::from_secs(21));
    cx.run_until_parked();
    assert!(age(cx).contains("9m"), "{}", age(cx));
}
