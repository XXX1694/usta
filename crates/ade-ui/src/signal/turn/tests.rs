use std::sync::Arc;

use ade_core::{Stage, TraceEvent, TraceKind};

use super::*;

fn at(seconds: i64) -> Option<DateTime<Utc>> {
    DateTime::from_timestamp(1_798_000_000 + seconds, 0)
}

fn said(session: SessionId, kind: TraceKind, text: &str) -> Arc<TraceEvent> {
    let text = text.to_owned();
    let said = TraceEvent::new(session, Stage::Direct, "claude", kind, text.clone());
    Arc::new(said.with_payload(TracePayload::Text { text }).finished())
}

fn checked(session: SessionId, check: &str, status: GateStatus) -> Arc<TraceEvent> {
    let payload = TracePayload::Gate {
        check: check.to_owned(),
        command: check.to_owned(),
        status,
        output: String::new(),
        ended: None,
    };
    let checked = TraceEvent::new(session, Stage::Direct, "usta", TraceKind::GateCheck, check);
    Arc::new(checked.with_payload(payload).finished())
}

#[test]
fn of_two_stored_turns_the_later_one_is_kept() {
    let (turns, session) = (Turns::default(), SessionId::new());
    let turn = |asked_at, files| Turn {
        asked_at,
        files,
        ..Turn::default()
    };
    let files = |turns: &Turns| turns.of(session, None).map(|turn| turn.files);
    assert_eq!(files(&turns), None);
    turns.learns(session, turn(at(20), Files::Edited));
    turns.learns(session, turn(at(10), Files::Untouched));
    assert_eq!(files(&turns), Some(Files::Edited), "a read that came late");
    turns.learns(session, turn(at(30), Files::Untouched));
    assert_eq!(files(&turns), Some(Files::Untouched));
    turns.forget_what_was_stored();
    assert_eq!(files(&turns), None);
}

#[test]
fn what_is_heard_without_its_request_goes_on_from_the_stored_turn() {
    let (turns, session) = (Turns::default(), SessionId::new());
    let names = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
    let stored = Turn {
        files: Files::Untouched,
        ends_with_a_question: true,
        asked_at: at(10),
        passed: names(&["lint", "test"]),
        failed: names(&["types"]),
        ..Turn::default()
    };
    let mut heard = Timeline::from_events([
        checked(session, "lint", GateStatus::Failed),
        checked(session, "types", GateStatus::Passed),
        said(session, TraceKind::Message, "Both are looked at."),
    ]);
    let alone = turns.of(session, Some(&heard)).unwrap();
    assert_eq!((alone.files, alone.asked_at), (Files::Unknown, None));

    turns.learns(session, stored);
    let whole = turns.of(session, Some(&heard)).unwrap();
    assert_eq!((whole.files, whole.asked_at), (Files::Untouched, at(10)));
    assert_eq!(whole.passed, names(&["test", "types"]));
    assert_eq!(whole.failed, names(&["lint"]));
    assert!(!whole.ends_with_a_question, "the last words are the later");

    heard.apply(said(session, TraceKind::Prompt, "And the tax?"));
    let next = turns.of(session, Some(&heard)).unwrap();
    assert_ne!(
        next.asked_at,
        at(10),
        "a request that was heard begins anew"
    );
    assert!(next.passed.is_empty() && next.failed.is_empty());
}

fn read(session: SessionId, file: usize) -> Arc<TraceEvent> {
    let payload = TracePayload::Tool {
        tool: "Read".to_owned(),
        input: serde_json::json!({ "file_path": format!("/work/shop/{file}.js") }),
        output: Some("total = sum".to_owned()),
        status: ade_core::ToolStatus::Completed,
    };
    let read = TraceEvent::new(
        session,
        Stage::Direct,
        "claude",
        TraceKind::ToolCall,
        "read",
    );
    Arc::new(read.with_payload(payload).finished())
}

fn edited(session: SessionId) -> Arc<TraceEvent> {
    let payload = TracePayload::FileEdit {
        path: "/work/shop/menu.js".to_owned(),
        added: 1,
        removed: 0,
        diff: String::new(),
    };
    let edit = TraceEvent::new(
        session,
        Stage::Direct,
        "claude",
        TraceKind::FileEdit,
        "menu",
    );
    Arc::new(edit.with_payload(payload).finished())
}

#[test]
fn a_turn_whose_beginning_was_cut_does_not_say_that_no_file_was_touched() {
    let (turns, session) = (Turns::default(), SessionId::new());
    let asked = said(session, TraceKind::Prompt, "Add a cappuccino for 1100");
    let asked_at = Some(asked.started_at);
    let mut heard = Timeline::from_events([asked, edited(session)]);
    for file in 0..40 {
        heard.apply(read(session, file));
        heard.apply(said(session, TraceKind::Message, "Reading on."));
    }
    let whole = turns.of(session, Some(&heard)).unwrap();
    assert_eq!((whole.files, whole.asked_at), (Files::Edited, asked_at));

    assert!(heard.keep_events(20), "the beginning leaves the memory");
    let cut = turns.of(session, Some(&heard)).unwrap();
    assert_eq!(cut.asked_at, asked_at, "the request is kept");
    assert_eq!(cut.files, Files::Unknown, "what followed it is not");
    assert!(!cut.is_told_whole());

    let before = Turn {
        files: Files::Untouched,
        asked_at: at(10),
        ..Turn::default()
    };
    turns.learns(session, before);
    let still = turns.of(session, Some(&heard)).unwrap();
    assert_eq!(still.files, Files::Unknown, "the turn before tells nothing");

    let read_again = Turn {
        files: Files::Edited,
        asked_at,
        ..Turn::default()
    };
    turns.learns(session, read_again);
    let again = turns.of(session, Some(&heard)).unwrap();
    assert_eq!((again.files, again.asked_at), (Files::Edited, asked_at));
    assert!(again.is_told_whole());
}
