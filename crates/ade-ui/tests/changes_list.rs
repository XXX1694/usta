#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, TaskSession, TraceEvent, TraceKind, TracePayload};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext, point, px};
use support::settings::click;
use support::{feed, frame, open, open_session, project, session, trace};

const FILES: usize = 120;
const DIFF: &str =
    "@@ -1,3 +1,4 @@\n fn total() -> Money {\n-    one()\n+    one()\n+        + two()\n }\n";

fn path(file: usize) -> String {
    format!("src/checkout/total_{file}.rs")
}

fn edit(of: &TaskSession, file: usize) -> TraceEvent {
    trace(of, TraceKind::FileEdit, "Edited a file")
        .with_payload(TracePayload::FileEdit {
            path: path(file),
            added: 2,
            removed: 1,
            diff: DIFF.to_owned(),
        })
        .finished()
}

fn built(cx: &mut VisualTestContext, file: usize) -> bool {
    cx.update(|window, _| window.try_find(ids::changed_file(&path(file))).is_some())
}

fn wheel(cx: &mut VisualTestContext, by: f32) {
    let middle = cx.update(|window, _| window.find(ids::CHANGES_SCROLL).bounds().center());
    cx.simulate_event(ScrollEvent {
        position: middle,
        delta: ScrollDelta::Pixels(point(px(0.), px(by))),
        ..ScrollEvent::default()
    });
    frame(cx);
}

#[gpui_kit::test]
fn only_the_changed_files_in_view_are_built_and_the_rest_come_with_scrolling(
    cx: &mut TestAppContext,
) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let busy = session(&harbor, "Rename the money type", AgentStatus::Working);
    let mut events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(busy.clone())),
    ];
    events.extend((0..FILES).map(|file| BusEvent::Trace(Arc::new(edit(&busy, file)))));
    feed(&shell, cx, events);
    open_session(&shell, cx, busy.id);
    frame(cx);

    assert!(built(cx, 0));
    let pinned = |cx: &mut VisualTestContext| {
        cx.update(|window, _| window.try_find(ids::CHANGES_PINNED).is_some())
    };
    assert!(!pinned(cx), "the first file still shows its own head");
    wheel(cx, -60.);
    assert!(pinned(cx), "the head of the file being read stays in sight");
    let first = ids::pinned(ids::viewed(&path(0)));
    click(first, cx);
    cx.update(|window, _| {
        assert_eq!(window.find(ids::viewed(&path(0))).checked(), Some(true));
    });
    assert!(!pinned(cx), "a file put aside folds back to its own head");
    assert!(!built(cx, FILES - 1), "a file far below is not built yet");
    let shown = (0..FILES).filter(|file| built(cx, *file)).count();
    assert!(shown < FILES / 2, "{shown} of {FILES} files were built");

    for _ in 0..FILES {
        wheel(cx, -2_000.);
    }
    assert!(built(cx, FILES - 1), "the last file comes into view");
    assert!(!built(cx, 0), "and the first one is let go");

    click(ids::viewed(&path(FILES - 1)), cx);
    cx.update(|window, _| {
        assert_eq!(
            window.find(ids::viewed(&path(FILES - 1))).checked(),
            Some(true)
        );
    });
    feed(
        &shell,
        cx,
        vec![BusEvent::Trace(Arc::new(edit(&busy, FILES)))],
    );
    wheel(cx, -2_000.);
    assert!(
        built(cx, FILES),
        "a file edited later joins the end of the list"
    );
    cx.update(|window, _| {
        assert_eq!(
            window.find(ids::viewed(&path(FILES - 1))).checked(),
            Some(true),
            "what was marked as viewed stays so"
        );
    });
}
