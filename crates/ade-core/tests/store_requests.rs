#![allow(clippy::unwrap_used, clippy::expect_used)]

use ade_core::{
    Asked, AskedKind, PermissionDecision, QuestionAnswer, SessionId, Stage, Store, TraceEvent,
    TraceKind, TracePayload,
};

fn permission(session: SessionId, decision: Option<PermissionDecision>) -> TraceEvent {
    let asked = Asked::new(AskedKind::Input, "TOKEN=sk-very-secret-value").at("/x/.env");
    TraceEvent::new(
        session,
        Stage::Direct,
        "claude",
        TraceKind::Permission,
        "Write asks",
    )
    .with_payload(TracePayload::Permission {
        request_id: "permission-1".to_owned(),
        tool: "Write".to_owned(),
        detail: "/x/.env".to_owned(),
        asked: decision.is_none().then_some(asked),
        decision,
    })
}

fn question(session: SessionId, answer: Option<QuestionAnswer>) -> TraceEvent {
    TraceEvent::new(
        session,
        Stage::Direct,
        "claude",
        TraceKind::Question,
        "Which store?",
    )
    .with_payload(TracePayload::Question {
        request_id: "question-1-0".to_owned(),
        question: "Which store?".to_owned(),
        options: vec!["File".to_owned(), "Keychain".to_owned()],
        answer,
    })
}

#[test]
fn requests_nobody_can_answer_any_more_are_closed_in_the_file() {
    let store = Store::open_in_memory().unwrap();
    let session = SessionId::new();
    let open = [permission(session, None), question(session, None)];
    let done = [
        permission(session, Some(PermissionDecision::AllowOnce)).finished(),
        question(session, Some(QuestionAnswer::Chosen { index: 1 })).finished(),
    ];
    for event in open.iter().chain(&done) {
        store.upsert_trace_event(event).unwrap();
    }

    assert_eq!(store.close_requests().unwrap(), 2);
    assert_eq!(store.close_requests().unwrap(), 0);

    let kept = store.trace_events(session).unwrap();
    let of = |event: &TraceEvent| kept.iter().find(|row| row.id == event.id).unwrap();
    assert!(open.iter().all(|event| of(event).is_settled()));
    assert!(matches!(
        &of(&open[0]).payload,
        TracePayload::Permission { asked: None, decision: Some(PermissionDecision::Cancelled), detail, .. }
            if detail == "/x/.env"
    ));
    assert!(matches!(
        &of(&open[1]).payload,
        TracePayload::Question { answer: Some(QuestionAnswer::Skipped), options, .. }
            if options.len() == 2
    ));
    assert!(done.iter().all(|event| of(event).payload == event.payload));
}
