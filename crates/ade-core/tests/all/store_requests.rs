use ade_core::{
    Asked, AskedKind, Packing, PermissionDecision, QuestionAnswer, SessionId, Settled, Stage,
    Store, TaskSession, TraceEvent, TraceKind, TracePayload, time,
};
use chrono::TimeDelta;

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
        settled: None,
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
        several: None,
        answer,
        about: Vec::new(),
        settled: None,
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

fn wordy(mut card: TraceEvent) -> TraceEvent {
    match &mut card.payload {
        TracePayload::Permission { detail: words, .. }
        | TracePayload::Question {
            question: words, ..
        } => *words = "why it is asked ".repeat(80),
        _ => unreachable!("only cards are asked"),
    }
    card
}

#[test]
fn requests_are_closed_when_old_ones_are_packed() {
    let store = Store::open_in_memory().unwrap();
    let mut old = TaskSession::new("Shop", "", "/work/shop");
    old.updated_at = time::now() - TimeDelta::days(45);
    let fresh = TaskSession::new("Shop", "", "/work/shop");
    store.upsert_session(&old).unwrap();
    store.upsert_session(&fresh).unwrap();
    let decided = wordy(permission(old.id, Some(PermissionDecision::AllowOnce)).finished());
    let left = [
        wordy(permission(old.id, None)),
        wordy(question(old.id, None)),
        permission(fresh.id, None),
        question(fresh.id, None),
    ];
    for event in left.iter().chain([&decided]) {
        store.upsert_trace_event(event).unwrap();
    }
    let mut packing = Packing::default();
    while store.pack_old_details(time::now(), &mut packing).unwrap() {}
    assert_eq!(packing.events, 3);

    assert_eq!(store.close_requests().unwrap(), 4);
    assert_eq!(store.close_requests().unwrap(), 0);

    let mut kept = store.trace_events(old.id).unwrap();
    kept.extend(store.trace_events(fresh.id).unwrap());
    let of = |event: &TraceEvent| kept.iter().find(|row| row.id == event.id).unwrap();
    assert_eq!(of(&decided), &decided);
    for event in &left {
        assert!(!of(event).awaits_user() && !of(event).is_running());
        assert_eq!(of(event).summary, event.summary);
    }
}

#[test]
fn a_card_that_cannot_be_read_keeps_no_other_open() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let store = Store::open(&file).unwrap();
    let session = SessionId::new();
    let cards = [
        permission(session, None),
        question(session, None),
        permission(session, None),
    ];
    for card in &cards {
        store.upsert_trace_event(card).unwrap();
    }
    let connection = rusqlite::Connection::open(&file).unwrap();
    for (card, garbled) in cards.iter().zip(["x'0901'", "'{}'"]) {
        let garble = format!("UPDATE trace_events SET payload = {garbled} WHERE id = ?1");
        connection.execute(&garble, [card.id.to_string()]).unwrap();
    }
    assert_eq!(store.close_requests().unwrap(), 1);
    assert_eq!(store.close_requests().unwrap(), 0);
}

fn how(mut card: TraceEvent, by: Settled) -> TraceEvent {
    if let TracePayload::Permission { settled, .. } | TracePayload::Question { settled, .. } =
        &mut card.payload
    {
        *settled = Some(by);
    }
    card
}

#[test]
fn a_card_nobody_saw_through_claims_no_answer_after_a_restart() {
    let store = Store::open_in_memory().unwrap();
    let session = SessionId::new();
    let allowed = || permission(session, Some(PermissionDecision::AllowOnce)).finished();
    let left = [
        how(permission(session, None), Settled::Elsewhere),
        how(question(session, None), Settled::Elsewhere),
        how(allowed(), Settled::Sent),
    ];
    let known = how(allowed(), Settled::Elsewhere);
    let ran = how(allowed(), Settled::Runs);
    for event in left.iter().chain([&known, &ran]) {
        store.upsert_trace_event(event).unwrap();
    }
    assert_eq!(store.close_requests().unwrap(), 4);
    assert_eq!(store.close_requests().unwrap(), 0);
    let kept = store.trace_events(session).unwrap();
    let of = |event: &TraceEvent| kept.iter().find(|row| row.id == event.id).unwrap();
    for event in &left {
        assert_eq!(of(event).settled_by(), None, "nobody knows who answered");
        assert!(!matches!(
            of(event).payload,
            TracePayload::Permission {
                decision: Some(PermissionDecision::AllowOnce),
                ..
            }
        ));
    }
    assert_eq!(of(&known), &known, "what is known stays");
    assert_eq!(of(&ran), &how(ran.clone(), Settled::Here), "it did run");
}
