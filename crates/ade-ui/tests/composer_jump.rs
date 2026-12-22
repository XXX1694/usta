#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, TraceKind};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    Modifiers, ScrollDelta, ScrollWheelEvent, TestAppContext, VisualTestContext, point, px,
};

use support::{feed, frame, open, open_session, project, session, trace};

fn wheel(cx: &mut VisualTestContext, by: f32) {
    let middle = cx.update(|window, _| window.find(ids::SESSION_TIMELINE).bounds().center());
    cx.simulate_event(ScrollWheelEvent {
        position: middle,
        delta: ScrollDelta::Pixels(point(px(0.), px(by))),
        modifiers: Modifiers::default(),
        ..Default::default()
    });
    frame(cx);
    frame(cx);
}

fn offered(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, _| window.try_find(ids::JUMP_TO_LATEST).is_some())
}

#[gpui_kit::test]
fn a_button_brings_a_scrolled_feed_back_to_the_end(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let chat = session(&harbor, "Biometric unlock", AgentStatus::Idle);
    let mut events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(chat.clone())),
    ];
    for step in 0..80 {
        let said = trace(&chat, TraceKind::Message, &format!("step {step}")).finished();
        events.push(BusEvent::Trace(Arc::new(said)));
    }
    feed(&shell, cx, events);
    open_session(&shell, cx, chat.id);
    frame(cx);
    assert!(!offered(cx));

    wheel(cx, 600.);
    assert!(offered(cx));

    cx.update(|window, cx| window.click(ids::JUMP_TO_LATEST, cx));
    frame(cx);
    frame(cx);
    assert!(!offered(cx));
    let later = trace(&chat, TraceKind::Message, "one more").finished();
    feed(&shell, cx, vec![BusEvent::Trace(Arc::new(later))]);
    assert!(!offered(cx));

    wheel(cx, 600.);
    assert!(offered(cx));
    wheel(cx, -100_000.);
    assert!(!offered(cx));
}
