use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, EventId, ToolStatus, TraceEvent, TraceKind, TracePayload};
use ade_ui::ids;
use ade_words::{Tongue, here};
use gpui_kit::base::test_support::{TextSnapshot, texts};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{ElementId, TestAppContext, VisualTestContext, px, size};
use serde_json::json;

use crate::chat_calls::call;
use crate::pages::spoken;
use crate::support::pointer::bounds;
use crate::support::{command, feed, frame, open, open_session, project, session, trace};

const WIDTHS: [f32; 5] = [1440., 1120., 1000., 960., 880.];

fn drawn_parts(cx: &mut VisualTestContext, of: EventId) -> Vec<TextSnapshot> {
    frame(cx);
    let line = ids::row_parts(of);
    cx.update(|window, _| {
        let drawn = texts(window).into_iter();
        drawn.filter(|text| text.path().contains(&line)).collect()
    })
}

fn said_whole(cx: &mut VisualTestContext, of: EventId) -> String {
    let line: ElementId = ids::row_parts(of);
    cx.update(|window, _| {
        let found = window.find(line);
        found.label().map(ToOwned::to_owned).unwrap_or_default()
    })
}

#[gpui_kit::test]
fn a_narrow_chat_gives_up_whole_parts_of_what_was_done(cx: &mut TestAppContext) {
    let _here = here(Tongue::Russian);
    let harbor = project("harbor_app");
    let of = session(&harbor, "Lost cent", AgentStatus::Idle);
    let edit = trace(&of, TraceKind::FileEdit, "split.dart")
        .with_payload(TracePayload::FileEdit {
            path: "lib/split.dart".to_owned(),
            added: 4,
            removed: 1,
            diff: String::new(),
        })
        .finished();
    let first = edit.id;
    let mut read: TraceEvent = call(&of, "Read", ToolStatus::Completed);
    read.payload = TracePayload::Tool {
        tool: "Read".to_owned(),
        input: json!({ "file_path": "lib/money.dart" }),
        output: None,
        status: ToolStatus::Completed,
    };
    let search = call(&of, "Grep", ToolStatus::Completed);
    let told = [
        spoken(&of, TraceKind::Prompt, "Fix the lost cent".to_owned()),
        edit,
        command(&of, "flutter test"),
        read,
        search,
    ];
    let (shell, cx) = open(cx, None);
    let mut known = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(of.clone())),
    ];
    known.extend(
        told.into_iter()
            .map(|event| BusEvent::Trace(Arc::new(event))),
    );
    feed(&shell, cx, known);
    open_session(&shell, cx, of.id);

    let mut fewest = usize::MAX;
    for width in WIDTHS {
        cx.simulate_resize(size(px(width), px(720.)));
        let parts = drawn_parts(cx, first);
        let whole = said_whole(cx, first);
        let written: String = parts.iter().map(TextSnapshot::text).collect();
        assert_eq!(written, whole, "every part is written whole at {width}");
        let room = bounds(cx, ids::row_parts(first)).unwrap();
        let seen: Vec<&TextSnapshot> = parts.iter().filter(|part| part.visible()).collect();
        for part in &seen {
            let place = part.bounds();
            assert!(
                place.right() <= room.right() + px(0.5)
                    && place.bottom() <= room.bottom() + px(0.5),
                "{} is cut at {width}: {place:?} in {room:?}",
                part.text()
            );
        }
        fewest = fewest.min(seen.len());
    }
    assert!(fewest < 4, "no width here was narrow enough");
}
