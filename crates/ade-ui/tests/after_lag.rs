#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    BusEvent, BusRecv, Store, TaskSession, TimelineItem, TraceEvent, TraceKind, TracePayload, time,
};
use ade_ui::Shell;
use ade_ui::cockpit::Cockpit;
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use support::wakeups::pass;
use support::{cockpit, feed, frame, open, open_session, trace, wait_until, world};

const ARRIVED: usize = 40;

struct Stage {
    shell: Entity<Shell>,
    cockpit: Entity<Cockpit>,
    session: TaskSession,
}

impl Stage {
    fn told(&self, cx: &VisualTestContext) -> Vec<String> {
        self.cockpit.read_with(cx, |cockpit, _| {
            let timeline = cockpit.state().timeline(self.session.id).unwrap();
            let said = timeline.items().iter().map(|item| match item {
                TimelineItem::Text(event) => text(event),
                _ => "not a message".to_owned(),
            });
            said.collect()
        })
    }

    fn lags(&self, cx: &mut VisualTestContext) {
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.receive(vec![BusRecv::Lagged(3)], cx);
        });
        cx.executor().advance_clock(Duration::from_millis(500));
        wait_until(cx, "the store to be read", |cx| {
            self.cockpit
                .read_with(cx, |cockpit, _| cockpit.skipped_events() == 0)
        });
        frame(cx);
    }
}

fn text(event: &TraceEvent) -> String {
    match &event.payload {
        TracePayload::Text { text } => text.clone(),
        _ => event.summary.clone(),
    }
}

fn notes(session: &TaskSession, count: i64) -> Vec<TraceEvent> {
    let begin = time::now() - chrono::Duration::hours(3);
    (0..count)
        .map(|at| {
            let mut said = trace(session, TraceKind::Message, &format!("note {at}")).finished();
            said.started_at = begin + chrono::Duration::seconds(at);
            said
        })
        .collect()
}

fn names(range: impl Iterator<Item = usize>) -> Vec<String> {
    range.map(|at| format!("note {at}")).collect()
}

fn stage<'a>(
    cx: &'a mut TestAppContext,
    session: TaskSession,
    store: &Arc<Store>,
    live: &[TraceEvent],
) -> (Stage, &'a mut VisualTestContext) {
    let (project, _, _, _) = world();
    store.upsert_session(&session).unwrap();
    let (shell, cx) = open(cx, None);
    let cockpit = cockpit(&shell, cx);
    let mut events = vec![
        BusEvent::Project(Arc::new(project)),
        BusEvent::Session(Arc::new(session.clone())),
    ];
    events.extend(live.iter().cloned().map(Arc::new).map(BusEvent::Trace));
    feed(&shell, cx, events);
    cockpit.update(cx, |cockpit, cx| cockpit.use_store(store.clone(), cx));
    open_session(&shell, cx, session.id);
    frame(cx);
    let stage = Stage {
        shell,
        cockpit,
        session,
    };
    (stage, cx)
}

#[gpui_kit::test]
fn a_long_session_keeps_its_end_after_a_lag(cx: &mut TestAppContext) {
    let (_, session, _, _) = world();
    let store = Arc::new(Store::open_in_memory().unwrap());
    let events = notes(&session, 2_000);
    for event in &events {
        store.upsert_trace_event(event).unwrap();
    }
    let (stage, cx) = stage(cx, session, &store, &[]);
    let before = stage.told(cx);
    assert_eq!(before.last().map(String::as_str), Some("note 1999"));

    stage.lags(cx);
    assert_eq!(stage.told(cx), before);
    let last = ids::timeline_event(events[1_999].id);
    cx.update(|window, _| assert!(window.find(last).visible()));
}

#[gpui_kit::test]
fn what_was_missed_is_put_where_it_happened(cx: &mut TestAppContext) {
    let (_, session, _, _) = world();
    let store = Arc::new(Store::open_in_memory().unwrap());
    let events = notes(&session, 31);
    let mut unfinished = events[5].clone();
    unfinished.finished_at = None;
    unfinished.summary = "note 5, half of it".to_owned();
    for event in &events[..30] {
        store.upsert_trace_event(event).unwrap();
    }
    store.upsert_trace_event(&unfinished).unwrap();
    let live: Vec<TraceEvent> = [&events[..10], &events[15..]].concat();
    let (stage, cx) = stage(cx, session, &store, &live);
    assert_eq!(stage.told(cx), names((0..10).chain(15..31)));

    stage.lags(cx);
    assert_eq!(stage.told(cx), names(0..31));
    let last = ids::timeline_event(events[30].id);
    cx.update(|window, _| assert!(window.find(last).visible()));

    let next = trace(&stage.session, TraceKind::Message, "note 31").finished();
    let id = ids::timeline_event(next.id);
    feed(&stage.shell, cx, vec![BusEvent::Trace(Arc::new(next))]);
    assert_eq!(stage.told(cx), names(0..32));
    pass(ARRIVED, cx);
    cx.update(|window, _| assert!(window.find(id).visible()));
}
