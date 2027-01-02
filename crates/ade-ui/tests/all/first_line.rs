use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, TraceKind};
use ade_ui::ids;
use gpui_kit::{TestAppContext, px, size};

use crate::pages::spoken;
use crate::support::pointer::bounds;
use crate::support::wakeups::{UNTIL_IT_STANDS, let_the_toolkit_rest, nudge, pass};
use crate::support::{feed, open, open_session, project, session, trace};

const WIDE: f32 = 1000.;
const HEIGHTS: std::ops::Range<usize> = 700..727;
const PARAGRAPHS: usize = 12;
const LINE: &str = "The header is not pinned because its parent is the scroller and not the \
                    table, so every row that comes is measured again. ";

#[gpui_kit::test]
fn a_first_line_that_is_cut_stays_covered_and_asks_for_no_frames(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let of = session(&harbor, "Invoice table", AgentStatus::Idle);
    let asked = spoken(&of, TraceKind::Prompt, "Why does the table jump".to_owned());
    let told = vec![LINE.repeat(3); PARAGRAPHS].join("\n\n");
    let told = trace(&of, TraceKind::Message, &told).finished();
    let (shell, cx) = open(cx, None);
    let known = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(of.clone())),
        BusEvent::Trace(Arc::new(asked)),
        BusEvent::Trace(Arc::new(told)),
    ];
    feed(&shell, cx, known);
    open_session(&shell, cx, of.id);
    let_the_toolkit_rest(cx);
    for height in HEIGHTS.step_by(3) {
        cx.simulate_resize(size(px(WIDE), px(height as f32)));
        pass(UNTIL_IT_STANDS, cx);
        assert!(bounds(cx, ids::SESSION_TIMELINE).is_some());
        let asked_for: usize = (0..UNTIL_IT_STANDS)
            .map(|_| {
                let asked = nudge(cx);
                pass(1, cx) + asked
            })
            .sum();
        assert_eq!(asked_for, 0, "the chat does not rest at {height}");
    }
}
