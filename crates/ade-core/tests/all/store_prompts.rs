use ade_core::{SessionId, Stage, Store, TraceEvent, TraceKind, TracePayload, time};
use chrono::TimeDelta;

#[test]
fn the_last_messages_of_one_session_are_read_and_nothing_else() {
    let store = Store::open_in_memory().unwrap();
    let (session, other) = (SessionId::new(), SessionId::new());
    let now = time::now();
    let said = |of: SessionId, kind: TraceKind, text: &str, minutes: i64| {
        let at = now + TimeDelta::minutes(minutes);
        let event = TraceEvent::new(of, Stage::Direct, "claude", kind, "short");
        let text = text.to_owned();
        let event = event.with_payload(TracePayload::Text { text });
        store
            .upsert_trace_event(&event.with_timestamps(at, Some(at)))
            .unwrap();
    };
    said(session, TraceKind::Prompt, "first of all", 1);
    said(session, TraceKind::Message, "an answer", 2);
    said(session, TraceKind::Prompt, "second", 3);
    said(session, TraceKind::Prompt, "third", 4);
    said(other, TraceKind::Prompt, "elsewhere", 5);
    assert_eq!(store.prompts_of(session, 2).unwrap(), ["third", "second"]);
    assert_eq!(store.prompts_of(session, 9).unwrap().len(), 3);
}
