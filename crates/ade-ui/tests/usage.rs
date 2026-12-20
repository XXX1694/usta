#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, ContextUsage};
use ade_ui::ids;
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt;

use support::{feed, frame, open, open_session, project, session};

#[gpui_kit::test]
fn the_context_shows_as_a_bar_with_tokens_and_offers_compact_when_full(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let mut calm = session(&harbor, "Currency picker", AgentStatus::Idle);
    calm.context = Some(ContextUsage {
        used_tokens: 28_400,
        window_tokens: 200_000,
    });
    let mut full = session(&harbor, "Invoice table", AgentStatus::Idle);
    full.context = Some(ContextUsage {
        used_tokens: 151_000,
        window_tokens: 200_000,
    });
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(harbor)),
            BusEvent::Session(Arc::new(calm.clone())),
            BusEvent::Session(Arc::new(full.clone())),
        ],
    );
    open_session(&shell, cx, calm.id);
    frame(cx);
    cx.update(|window, _| {
        assert!(window.try_find(ids::USAGE_LINE).is_some(), "line");
        assert!(window.try_find(ids::USAGE_CONTEXT).is_some());
        assert!(window.try_find(ids::USAGE_COMPACT).is_none());
    });
    open_session(&shell, cx, full.id);
    frame(cx);
    cx.update(|window, _| {
        assert!(window.try_find(ids::USAGE_CONTEXT).is_some());
        assert!(window.try_find(ids::USAGE_COMPACT).is_some());
    });
}
