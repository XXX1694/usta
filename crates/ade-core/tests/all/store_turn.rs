use std::sync::Arc;

use ade_core::{
    BusEvent, EventId, SessionId, Stage, Store, TaskSession, ToolStatus, TraceEvent, TraceKind,
    TracePayload,
};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::json;

struct Talk {
    store: Store,
    session: SessionId,
    at: DateTime<Utc>,
}

impl Talk {
    fn new() -> Self {
        let store = Store::open_in_memory().unwrap();
        let session = TaskSession::new("Rounding", "", "/work/shop");
        store.upsert_session(&session).unwrap();
        Self {
            store,
            session: session.id,
            at: DateTime::from_timestamp(1_790_000_000, 0).unwrap(),
        }
    }

    fn puts(&mut self, kind: TraceKind, payload: TracePayload, parent: Option<EventId>) -> EventId {
        self.at += TimeDelta::seconds(1);
        let mut event = TraceEvent::new(self.session, Stage::Direct, "claude", kind, "said")
            .with_payload(payload)
            .with_timestamps(self.at, Some(self.at));
        event.parent_id = parent;
        let id = event.id;
        let kept = [BusEvent::Trace(Arc::new(event))];
        self.store.record(&kept).unwrap();
        id
    }

    fn says(&mut self, kind: TraceKind, parent: Option<EventId>) -> EventId {
        let text = "words".to_owned();
        self.puts(kind, TracePayload::Text { text }, parent)
    }

    fn calls(&mut self, tool: &str, kind: TraceKind, parent: Option<EventId>) -> EventId {
        let payload = TracePayload::Tool {
            tool: tool.to_owned(),
            input: json!({ "file_path": "/work/shop/basket.js", "description": "Look" }),
            output: Some("total = sum".to_owned()),
            status: ToolStatus::Completed,
        };
        self.puts(kind, payload, parent)
    }

    fn reads(&mut self) -> EventId {
        self.calls("Read", TraceKind::ToolCall, None)
    }

    fn last_turn(&self, most: usize) -> Vec<EventId> {
        let told = self.store.last_turn(self.session, most).unwrap();
        told.iter().map(|event| event.id).collect()
    }
}

#[test]
fn the_last_turn_begins_at_its_request_and_ends_with_the_talk() {
    let mut talk = Talk::new();
    assert_eq!(talk.last_turn(40), [], "nothing was asked yet");
    talk.says(TraceKind::Prompt, None);
    talk.reads();
    talk.says(TraceKind::Message, None);
    let asked = talk.says(TraceKind::Prompt, None);
    let read = talk.reads();
    let answered = talk.says(TraceKind::Message, None);

    assert_eq!(talk.last_turn(40), [asked, read, answered]);
    assert_eq!(talk.last_turn(3), [asked, read, answered]);
}

#[test]
fn a_turn_longer_than_asked_for_is_not_told_in_part() {
    let mut talk = Talk::new();
    talk.says(TraceKind::Prompt, None);
    talk.says(TraceKind::Message, None);
    talk.says(TraceKind::Prompt, None);
    talk.reads();
    talk.reads();
    talk.says(TraceKind::Message, None);

    assert_eq!(talk.last_turn(3), [], "its request is four events back");
    assert_eq!(talk.last_turn(4).len(), 4);
}

#[test]
fn a_request_to_a_subagent_does_not_begin_the_turn() {
    let mut talk = Talk::new();
    let asked = talk.says(TraceKind::Prompt, None);
    let launch = talk.calls("Agent", TraceKind::Subagent, None);
    let passed_on = talk.says(TraceKind::Prompt, Some(launch));
    let inside = talk.calls("Read", TraceKind::ToolCall, Some(launch));
    let answered = talk.says(TraceKind::Message, None);

    assert_eq!(
        talk.last_turn(40),
        [asked, launch, passed_on, inside, answered]
    );
}
