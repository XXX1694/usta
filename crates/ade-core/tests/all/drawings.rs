use std::sync::Arc;

use ade_core::{
    EventId, RowKind, SessionId, Stage, Store, TaskSession, Timeline, TimelineItem, TraceEvent,
    TraceKind, TracePayload,
};
use chrono::{TimeDelta, Utc};
use serde_json::json;

fn drawing(session: SessionId, key: &str, title: &str) -> TraceEvent {
    TraceEvent::new(session, Stage::Direct, "claude", TraceKind::Drawing, title)
        .with_id(EventId::derived(session, key))
        .with_payload(TracePayload::Drawing {
            key: key.to_owned(),
            drawing: json!({ "title": title }),
        })
        .finished()
}

fn said(session: SessionId, text: &str) -> TraceEvent {
    TraceEvent::new(session, Stage::Direct, "claude", TraceKind::Message, text).finished()
}

fn titles(items: &[TimelineItem]) -> Vec<String> {
    items
        .iter()
        .map(|item| match item {
            TimelineItem::Drawing(event) => format!("[{}]", event.summary),
            TimelineItem::Text(event) => event.summary.clone(),
            TimelineItem::Row(row) => format!("({})", row.label().text),
            other => format!("{other:?}"),
        })
        .collect()
}

#[test]
fn a_drawing_with_the_same_name_changes_in_its_place() {
    let session = SessionId::new();
    let mut timeline = Timeline::default();
    timeline.apply(Arc::new(said(session, "Here it is")));
    timeline.apply(Arc::new(drawing(session, "plan", "First")));
    timeline.apply(Arc::new(said(session, "And a word")));
    timeline.apply(Arc::new(drawing(session, "plan", "Second")));
    let again = TraceEvent::new(
        session,
        Stage::Direct,
        "claude",
        TraceKind::Drawing,
        "Second",
    )
    .with_payload(TracePayload::Redrawn {
        drawing: EventId::derived(session, "plan"),
    })
    .finished();
    timeline.apply(Arc::new(again));
    assert_eq!(
        titles(timeline.items()),
        ["Here it is", "[Second]", "And a word", "(Second)"]
    );
    let TimelineItem::Row(row) = &timeline.items()[3] else {
        panic!();
    };
    assert_eq!(row.kind(), RowKind::Redrawn);
}

#[test]
fn a_changed_drawing_keeps_its_place_after_a_restart() {
    let store = Store::open_in_memory().unwrap();
    let session = TaskSession::new("Plan", "", "/work/shop");
    store.upsert_session(&session).unwrap();
    let at = Utc::now();
    let when = |event: TraceEvent, seconds: i64| {
        let at = at + TimeDelta::seconds(seconds);
        event.with_timestamps(at, Some(at))
    };
    for event in [
        when(drawing(session.id, "plan", "First"), 0),
        when(said(session.id, "And a word"), 10),
        when(drawing(session.id, "plan", "Second"), 20),
    ] {
        store.upsert_trace_event(&event).unwrap();
    }
    let events = store.trace_events(session.id).unwrap();
    let told: Vec<&str> = events.iter().map(|event| event.summary.as_str()).collect();
    assert_eq!(told, ["Second", "And a word"]);
}
