#![allow(clippy::unwrap_used, clippy::expect_used)]

use ade_core::asked::{ASKED_BYTES, ASKED_LINES, revealed};
use ade_core::{
    Asked, AskedKind, PermissionDecision, SessionId, Stage, Store, TaskSession, TraceEvent,
    TraceKind, TracePayload, UserReply,
};

#[test]
fn what_the_agent_wrote_cannot_reorder_or_repaint_itself() {
    let command = "echo safe \u{202E}txt.exe\u{2066} \u{1b}[8m; rm -rf ~\r\u{7f}\u{200b}";
    assert_eq!(
        revealed(command),
        "echo safe ⟨U+202E⟩txt.exe⟨U+2066⟩ ␛[8m; rm -rf ~␍␡⟨U+200B⟩"
    );
    assert_eq!(revealed("one\n\ttwo — «три» 🚀"), "one\n\ttwo — «три» 🚀");
    assert_eq!(
        revealed("a\u{2028}b\u{85}c\u{e0041}"),
        "a⟨U+2028⟩b⟨U+0085⟩c⟨U+E0041⟩"
    );
}

#[test]
fn a_command_within_the_limit_is_kept_whole() {
    let command = "echo one\necho two";
    let asked = Asked::new(AskedKind::Command, command);
    assert_eq!(asked.text, command);
    assert_eq!(asked.tail, "");
    assert_eq!(asked.hidden, 0);
}

#[test]
fn a_huge_command_keeps_its_end_and_says_how_much_is_missing() {
    let command = format!("start;{}; rm -rf ~/work", "é".repeat(ASKED_BYTES));
    let asked = Asked::new(AskedKind::Command, &command);
    assert!(asked.text.starts_with("start;"));
    assert!(asked.tail.ends_with("; rm -rf ~/work"));
    assert!(asked.text.len() + asked.tail.len() <= ASKED_BYTES);
    let kept = asked.text.chars().count() + asked.tail.chars().count();
    assert_eq!(asked.hidden, (command.chars().count() - kept) as u64);
}

#[test]
fn too_many_lines_are_cut_in_the_middle() {
    let command: String = (0..ASKED_LINES * 3)
        .map(|line| format!("echo {line}\n"))
        .collect();
    let asked = Asked::new(AskedKind::Command, &command);
    assert!(asked.hidden > 0);
    assert!(asked.text.lines().count() + asked.tail.lines().count() <= ASKED_LINES);
    assert!(
        asked
            .tail
            .ends_with(&format!("echo {}\n", ASKED_LINES * 3 - 1))
    );
}

#[test]
fn a_cut_change_keeps_the_sign_of_every_line() {
    let diff = format!(
        "+{}\n-gone\n+{}",
        "a".repeat(ASKED_BYTES),
        "b".repeat(ASKED_BYTES)
    );
    let asked = Asked::new(AskedKind::Change, &diff);
    assert!(asked.text.starts_with('+'));
    assert!(asked.tail.starts_with('+'));
    assert!(asked.hidden > 0);
}

#[test]
fn a_permission_stored_before_the_full_form_still_loads() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("usta.sqlite");
    let session = TaskSession::new("Persisted", "prompt", "/tmp/project");
    let event = TraceEvent::new(
        session.id,
        Stage::Direct,
        "Claude",
        TraceKind::Permission,
        "Bash asks",
    );
    {
        let store = Store::open(&path).unwrap();
        store.upsert_session(&session).unwrap();
        store.upsert_trace_event(&event).unwrap();
    }
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute(
            "UPDATE trace_events SET payload = ?1",
            [r#"{"type":"permission","request_id":"permission-1","tool":"Bash","detail":"ls","decision":null}"#],
        )
        .unwrap();

    let stored = Store::open(&path)
        .unwrap()
        .trace_events(session.id)
        .unwrap();
    assert!(matches!(
        &stored[0].payload,
        TracePayload::Permission { detail, asked: None, .. } if detail == "ls"
    ));
}

#[test]
fn a_settled_permission_no_longer_holds_what_it_asked_about() {
    let event = TraceEvent::new(
        SessionId::new(),
        Stage::Direct,
        "Claude",
        TraceKind::Permission,
        "Write asks",
    )
    .with_payload(TracePayload::Permission {
        request_id: "permission-1".to_owned(),
        tool: "Write".to_owned(),
        detail: ".env".to_owned(),
        asked: Some(Asked::new(AskedKind::Change, "+TOKEN=1")),
        decision: None,
    });
    assert!(matches!(
        event.settled().payload,
        TracePayload::Permission {
            asked: None,
            decision: Some(PermissionDecision::Cancelled),
            ..
        }
    ));
}

#[test]
fn a_reply_without_a_reason_still_reads() {
    let reply: UserReply = serde_json::from_str(&format!(
        r#"{{"type":"permission","session_id":"{}","request_id":"p","decision":"deny"}}"#,
        SessionId::new()
    ))
    .unwrap();
    assert!(matches!(reply, UserReply::Permission { reason: None, .. }));
}

#[test]
fn what_is_never_saved_is_shown_but_not_written() {
    let asked = Asked::new(AskedKind::Input, "text: ••••").never_saving("text: hunter2");
    assert_eq!(asked.shown(), "text: hunter2");

    let written = serde_json::to_string(&asked).unwrap();
    assert!(!written.contains("hunter2"), "{written}");
    let read: Asked = serde_json::from_str(&written).unwrap();
    assert_eq!(read.shown(), "text: ••••");

    let long = format!("start {} end", "x".repeat(2 * ASKED_BYTES));
    let shown = Asked::new(AskedKind::Input, "").never_saving(&long);
    let shown = shown.shown();
    assert!(shown.starts_with("start") && shown.ends_with("end"));
    assert!(shown.contains("characters are not shown") && shown.len() < 2 * ASKED_BYTES);
}
