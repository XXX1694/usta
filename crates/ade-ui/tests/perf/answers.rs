use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, TraceKind, TracePayload};
use ade_ui::ids;
use gpui_kit::TestAppContext;

use crate::support::answers::answer;
use crate::support::{feed, open, open_session, project, session, trace};
use crate::{FRAMES, Frames, wheel, within_budget};

const ANSWERS: usize = 60;

#[gpui_kit::test]
#[ignore = "a measurement: cargo test -p ade-ui --release --test perf -- --ignored --nocapture"]
fn long_answers_are_scrolled_within_the_frame_budget(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let read = session(&harbor, "Biometric unlock", AgentStatus::Done);
    let mut events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(read.clone())),
    ];
    events.extend((0..ANSWERS).map(|number| {
        let text = answer(number);
        let told = trace(&read, TraceKind::Message, "an answer");
        let told = told.with_payload(TracePayload::Text { text });
        BusEvent::Trace(Arc::new(told.finished()))
    }));
    feed(&shell, cx, events);
    open_session(&shell, cx, read.id);

    for (name, step) in [
        ("long_answers_scroll_240_px_a_frame", 240.),
        ("long_answers_scroll_30_px_a_frame", 30.),
    ] {
        let mut scroll = Frames::new(name);
        for at in 0..FRAMES {
            let by = if at < FRAMES / 2 { step } else { -step };
            scroll.frame(cx, |cx| wheel(cx, ids::SESSION_TIMELINE, by));
        }
        within_budget(scroll.report(), "scrolled long answers");
    }
}
