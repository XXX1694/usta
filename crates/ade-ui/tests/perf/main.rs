#![allow(clippy::unwrap_used, clippy::expect_used)]

#[allow(dead_code)]
#[path = "../../../ade-core/tests/shared/script.rs"]
mod script;
#[allow(dead_code)]
#[path = "../all/support/mod.rs"]
mod support;

mod answers;
mod beside;
mod commits;
mod editor;
#[cfg(target_os = "macos")]
mod emulator;
mod files;
mod idle;
mod live;
mod overview;
mod page;
mod pair;
mod review;
mod rows;
mod services;
#[cfg(target_os = "macos")]
mod simulator;
mod team;
mod workline;

use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_core::{
    AgentStatus, BusEvent, TaskSession, ToolStatus, TraceEvent, TraceKind, TracePayload,
};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext, point, px};
use support::{cockpit, feed, open, open_session, project, session, trace};

const FRAME_BUDGET: Duration = Duration::from_micros(16_600);
const BACKLOG: usize = 6_000;
const BATCH: usize = 100;
const FRAMES: usize = 300;
const TICK: Duration = Duration::from_micros(16_667);
const EDITED_FILES: usize = 24;
const WIDE_CHANGE: usize = 300;
const DIFF: &str = "@@ -12,7 +12,9 @@\n fn total(items: &[Item]) -> Money {\n-    items.iter().map(|item| item.price).sum()\n+    items\n+        .iter()\n+        .map(|item| item.price * item.count)\n+        .sum()\n }\n";

struct Frames {
    name: &'static str,
    took: Vec<Duration>,
}

impl Frames {
    fn new(name: &'static str) -> Self {
        Self {
            name,
            took: Vec::new(),
        }
    }

    fn frame(&mut self, cx: &mut VisualTestContext, step: impl FnOnce(&mut VisualTestContext)) {
        let started = Instant::now();
        step(cx);
        cx.run_until_parked();
        cx.update(|window, cx| window.render_frame(cx));
        self.took.push(started.elapsed());
    }

    fn drawn_by_itself(
        &mut self,
        cx: &mut VisualTestContext,
        step: impl FnOnce(&mut VisualTestContext),
    ) {
        let started = Instant::now();
        step(cx);
        cx.run_until_parked();
        self.took.push(started.elapsed());
    }

    fn report(mut self) -> Duration {
        self.took.sort();
        let at = |share: f64| {
            let last = self.took.len().saturating_sub(1);
            self.took[((last as f64) * share).round() as usize]
        };
        let ms = |took: Duration| took.as_secs_f64() * 1_000.;
        let (median, p95, worst) = (at(0.5), at(0.95), at(1.));
        println!(
            "PERF {} frames={} median_ms={:.2} p95_ms={:.2} max_ms={:.2}",
            self.name,
            self.took.len(),
            ms(median),
            ms(p95),
            ms(worst)
        );
        p95
    }
}

fn memory(what: &str) {
    let asked = std::process::Command::new("/bin/ps")
        .args(["-o", "rss=", "-p", &std::process::id().to_string()])
        .output();
    let kilobytes = asked
        .ok()
        .and_then(|answer| String::from_utf8(answer.stdout).ok())
        .and_then(|text| text.trim().parse::<f64>().ok());
    match kilobytes {
        Some(kilobytes) => println!("PERF memory {what} rss_mb={:.0}", kilobytes / 1_024.),
        None => println!("PERF memory {what} rss_mb=unknown"),
    }
}

fn within_budget(p95: Duration, what: &str) {
    if cfg!(debug_assertions) {
        return;
    }
    assert!(
        p95 < FRAME_BUDGET,
        "{what}: 95% of frames must be built within {FRAME_BUDGET:?}, took {p95:?}"
    );
}

fn edit(of: &TaskSession, file: usize) -> TraceEvent {
    trace(of, TraceKind::FileEdit, "Edited total.rs")
        .with_payload(TracePayload::FileEdit {
            path: format!("src/checkout/total_{file}.rs"),
            added: 4,
            removed: 1,
            diff: DIFF.to_owned(),
        })
        .finished()
}

fn step(of: &TaskSession, at: usize) -> TraceEvent {
    if at % 5 == 2 {
        return edit(of, at % EDITED_FILES);
    }
    match at % 5 {
        0 => trace(of, TraceKind::Message, "Reading the checkout flow").with_payload(
            TracePayload::Text {
                text: format!(
                    "Step {at}: the total ignored the item count, so a basket of three showed the price of one. I am changing the sum and the test that pinned the old number."
                ),
            },
        ),
        1 => trace(of, TraceKind::ToolCall, "Read 3 files").with_payload(TracePayload::Tool {
            tool: "Read".to_owned(),
            input: serde_json::json!({ "file_path": format!("src/checkout/total_{at}.rs") }),
            output: Some("fn total(items: &[Item]) -> Money".to_owned()),
            status: ToolStatus::Completed,
        }),
        3 => trace(of, TraceKind::Command, "Ran cargo test").with_payload(
            TracePayload::Command {
                command: "cargo test -p checkout".to_owned(),
                exit_code: Some(0),
                output: "test result: ok. 14 passed; 0 failed".to_owned(),
            },
        ),
        _ => trace(of, TraceKind::Thought, "Checking the rounding next"),
    }
    .finished()
}

fn steps(of: &TaskSession, from: usize, count: usize) -> Vec<BusEvent> {
    (from..from + count)
        .map(|at| BusEvent::Trace(Arc::new(step(of, at))))
        .collect()
}

fn wheel(cx: &mut VisualTestContext, over: &'static str, by: f32) {
    let middle = cx.update(|window, _| window.find(over).bounds().center());
    cx.simulate_event(ScrollEvent {
        position: middle,
        delta: ScrollDelta::Pixels(point(px(0.), px(by))),
        ..ScrollEvent::default()
    });
}

#[gpui_kit::test]
#[ignore = "a measurement: cargo test -p ade-ui --release --test perf -- --ignored --nocapture"]
fn a_long_timeline_is_drawn_within_the_frame_budget(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let busy = session(&harbor, "Basket total", AgentStatus::Working);
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(harbor)),
            BusEvent::Session(Arc::new(busy.clone())),
        ],
    );
    open_session(&shell, cx, busy.id);
    let cockpit = cockpit(&shell, cx);
    let send = |cx: &mut VisualTestContext, events: Vec<BusEvent>| {
        cockpit.update(cx, |cockpit, cx| {
            cockpit.receive(
                events.into_iter().map(ade_core::BusRecv::Event).collect(),
                cx,
            );
        });
    };

    send(cx, steps(&busy, 0, 10));
    memory("a_session_with_10_rows");
    let mut short = Frames::new("timeline_redraw_10_rows");
    for _ in 0..60 {
        short.frame(cx, |cx| cockpit.update(cx, |_, cx| cx.notify()));
    }
    short.report();

    let started = Instant::now();
    let mut backlog = Frames::new("timeline_backlog_100_events_a_frame");
    for batch in 0..BACKLOG / BATCH {
        backlog.frame(cx, |cx| send(cx, steps(&busy, batch * BATCH, BATCH)));
    }
    println!(
        "PERF timeline_backlog events={BACKLOG} total_ms={:.0}",
        started.elapsed().as_secs_f64() * 1_000.
    );
    backlog.report();
    let kept = cockpit.read_with(cx, |cockpit, _| {
        cockpit
            .state()
            .timeline(busy.id)
            .map_or(0, |timeline| timeline.len())
    });
    println!("PERF timeline_rows_kept={kept}");
    assert!(
        kept > 0 && kept < BACKLOG,
        "the timeline is trimmed, kept {kept}"
    );

    let mut stream = Frames::new("timeline_stream_1_event_a_frame");
    for at in 0..FRAMES {
        stream.frame(cx, |cx| send(cx, steps(&busy, BACKLOG + at, 1)));
    }
    within_budget(stream.report(), "a streaming timeline");

    let mut paced = Frames::new("timeline_stream_10_events_a_second");
    for at in 0..FRAMES {
        cx.executor().advance_clock(Duration::from_millis(100));
        cx.run_until_parked();
        let next = BACKLOG + FRAMES + at;
        paced.frame(cx, |cx| send(cx, steps(&busy, next, 1)));
    }
    within_budget(paced.report(), "a timeline of a busy agent");

    let mut scroll = Frames::new("timeline_scroll_240_px_a_frame");
    for at in 0..FRAMES {
        let by = if at < FRAMES / 2 { 240. } else { -240. };
        scroll.frame(cx, |cx| wheel(cx, ids::SESSION_TIMELINE, by));
    }
    within_budget(scroll.report(), "a scrolled timeline");

    let mut idle = Frames::new("timeline_redraw_without_changes");
    for _ in 0..FRAMES {
        idle.frame(cx, |cx| cockpit.update(cx, |_, cx| cx.notify()));
    }
    within_budget(idle.report(), "a redrawn timeline");
    memory("a_session_after_6300_events");
}

#[gpui_kit::test]
#[ignore = "a measurement: cargo test -p ade-ui --release --test perf -- --ignored --nocapture"]
fn a_change_across_many_files_is_drawn_within_the_frame_budget(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let busy = session(&harbor, "Rename the money type", AgentStatus::Working);
    let mut events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(busy.clone())),
    ];
    events.extend((0..WIDE_CHANGE).map(|file| BusEvent::Trace(Arc::new(edit(&busy, file)))));
    feed(&shell, cx, events);
    open_session(&shell, cx, busy.id);
    let cockpit = cockpit(&shell, cx);

    let mut redraw = Frames::new("changes_300_edited_files_redraw");
    for _ in 0..FRAMES {
        redraw.frame(cx, |cx| cockpit.update(cx, |_, cx| cx.notify()));
    }
    within_budget(redraw.report(), "a change across many files");

    let mut scroll = Frames::new("changes_300_edited_files_scroll_240_px_a_frame");
    for at in 0..FRAMES {
        let by = if at < FRAMES / 2 { -240. } else { 240. };
        scroll.frame(cx, |cx| wheel(cx, ids::CHANGES_SCROLL, by));
    }
    within_budget(scroll.report(), "a scrolled change across many files");
}
