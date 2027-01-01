use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;

use ade_core::{AgentKind, BusEvent, TaskSession, TraceKind, TracePayload};
use ade_ui::Shell;
use ade_ui::cockpit::CommitWords;
use ade_ui::{ids, prefs};
use chrono::TimeDelta;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::pointer::bounds;
use crate::support::review::{Desk, FILE, desk};
use crate::support::settings::click;
use crate::support::{feed, frame, open, trace, wait_until};

pub(crate) const TASK: &str = "Reword the notes of the harbor.";
pub(crate) const NAMED: &str = "Reword the notes of the harbor";
const ANSWER: &str = "Done. The notes of the harbor **greet** a guest who comes at night.\n\n\
                      Nothing else changed.";
pub(crate) const DESCRIBED: &str = "The notes of the harbor greet a guest who comes at night";
const DRAFTED: &str = "Greet the night guest in the notes";

fn session(desk: &Desk, cx: &mut VisualTestContext) -> TaskSession {
    desk.cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(desk.session).unwrap())
    })
}

pub(crate) fn turn(
    shell: &Entity<Shell>,
    desk: &Desk,
    agent: AgentKind,
    steps: &[(TraceKind, &str)],
    cx: &mut VisualTestContext,
) {
    let mut session = session(desk, cx);
    session.title = "Reword the notes…".to_owned();
    session.prompt = TASK.to_owned();
    session.agent = agent;
    session.touch();
    let mut events = vec![BusEvent::Session(Arc::new(session.clone()))];
    for (at, (kind, said)) in steps.iter().enumerate() {
        let payload = match kind {
            TraceKind::FileEdit => TracePayload::FileEdit {
                path: (*said).to_owned(),
                added: 1,
                removed: 1,
                diff: String::new(),
            },
            _ => TracePayload::Text {
                text: (*said).to_owned(),
            },
        };
        let mut event = trace(&session, *kind, said).with_payload(payload);
        event.started_at += TimeDelta::seconds(5 + i64::try_from(at).unwrap());
        events.push(BusEvent::Trace(Arc::new(event)));
    }
    feed(shell, cx, events);
}

pub(crate) fn proposed(desk: &Desk, cx: &mut VisualTestContext) -> Option<CommitWords> {
    frame(cx);
    desk.cockpit.read_with(cx, |cockpit, _| {
        let session = cockpit.state().session(desk.session)?;
        cockpit.commit_draft(session)
    })
}

pub(crate) fn committed(desk: &Desk, cx: &mut VisualTestContext) -> String {
    click(ids::CHANGES_COMMIT, cx);
    desk.wait_for(cx, "the commit to be made", |view| view.files.is_empty());
    let message = desk.repo.git(&["log", "-1", "--format=%B"]);
    message.trim().to_owned()
}

#[gpui_kit::test]
fn a_commit_nobody_named_says_what_the_agent_did(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let steps = [
        (TraceKind::Prompt, TASK),
        (TraceKind::FileEdit, FILE),
        (TraceKind::Message, ANSWER),
    ];
    turn(&shell, &desk, AgentKind::Shell, &steps, cx);
    desk.edit(cx);
    assert_eq!(committed(&desk, cx), DESCRIBED);
}

#[gpui_kit::test]
fn the_request_goes_under_what_the_agent_did_by_a_press(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let steps = [
        (TraceKind::Prompt, TASK),
        (TraceKind::FileEdit, FILE),
        (TraceKind::Message, ANSWER),
    ];
    turn(&shell, &desk, AgentKind::Shell, &steps, cx);
    desk.edit(cx);
    frame(cx);
    assert!(bounds(cx, ids::CHANGES_ADD_THE_REQUEST).is_some());
    click(ids::CHANGES_ADD_THE_REQUEST, cx);
    frame(cx);
    assert_eq!(committed(&desk, cx), format!("{DESCRIBED}\n\n{TASK}"));
}

#[gpui_kit::test]
fn an_answer_that_only_asks_leaves_the_name_to_the_request(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let steps = [
        (TraceKind::Prompt, TASK),
        (TraceKind::FileEdit, FILE),
        (
            TraceKind::Message,
            "Should the bell be named in the notes too?",
        ),
    ];
    turn(&shell, &desk, AgentKind::Shell, &steps, cx);
    desk.edit(cx);
    let words = proposed(&desk, cx).unwrap();
    assert_eq!(words.subject, NAMED);
    assert_eq!(words.request, None, "the line says it all");
    assert_eq!(committed(&desk, cx), NAMED);
}

#[gpui_kit::test]
fn edits_made_by_hand_are_named_after_the_request(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let steps = [(TraceKind::Prompt, TASK), (TraceKind::Message, ANSWER)];
    turn(&shell, &desk, AgentKind::Shell, &steps, cx);
    desk.edit(cx);
    assert_eq!(proposed(&desk, cx).unwrap().subject, NAMED);
}

#[gpui_kit::test]
fn a_task_with_a_key_is_named_by_what_was_done_and_stays_out_of_the_commit(
    cx: &mut TestAppContext,
) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let task = "Use sk-ant-api03-AbCdEf1234567890 as the key of the shop";
    let steps = [
        (TraceKind::Prompt, task),
        (TraceKind::FileEdit, FILE),
        (
            TraceKind::Message,
            "The shop reads its config at the start now.",
        ),
    ];
    turn(&shell, &desk, AgentKind::Shell, &steps, cx);
    desk.edit(cx);
    let words = proposed(&desk, cx).unwrap();
    assert_eq!(words.subject, "The shop reads its config at the start now");
    assert_eq!(words.request, None);
    assert!(bounds(cx, ids::CHANGES_ADD_THE_REQUEST).is_none());
}

#[gpui_kit::test]
fn a_key_in_the_task_and_in_the_answer_names_no_commit(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let task = "Use sk-ant-api03-AbCdEf1234567890 as the key of the shop";
    let answer = "The shop uses sk-ant-api03-AbCdEf1234567890 now.";
    let steps = [
        (TraceKind::Prompt, task),
        (TraceKind::FileEdit, FILE),
        (TraceKind::Message, answer),
    ];
    turn(&shell, &desk, AgentKind::Shell, &steps, cx);
    desk.edit(cx);
    assert_eq!(proposed(&desk, cx), None);
    cx.update(|window, _| {
        assert_eq!(window.find(ids::CHANGES_COMMIT).disabled(), Some(true));
    });
}

#[gpui_kit::test]
fn what_the_agent_read_in_a_file_of_keys_is_not_committed(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let read = "Seeded the admin of the harbor (admin, Passw0rd1) and reworded the notes.";
    let steps = [
        (TraceKind::Prompt, TASK),
        (TraceKind::FileEdit, FILE),
        (TraceKind::Message, read),
    ];
    turn(&shell, &desk, AgentKind::Shell, &steps, cx);
    desk.edit(cx);
    let words = proposed(&desk, cx).unwrap();
    assert_eq!(words.subject, NAMED);
    let made = committed(&desk, cx);
    assert_eq!(made, NAMED);
    assert!(!desk.repo.git(&["log", "--format=%B"]).contains("Passw0rd1"));
}

#[gpui_kit::test]
fn the_last_words_after_the_last_edit_describe_the_commit(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let steps = [
        (TraceKind::Prompt, TASK),
        (
            TraceKind::Message,
            "The notes of the harbor are short today.",
        ),
        (TraceKind::FileEdit, FILE),
        (TraceKind::Message, "The tests of the harbor run once more."),
        (TraceKind::Message, ANSWER),
    ];
    turn(&shell, &desk, AgentKind::Shell, &steps, cx);
    desk.edit(cx);
    assert_eq!(committed(&desk, cx), DESCRIBED);
}

fn answers(mut stream: TcpStream, said: &str) {
    let mut asked = Vec::new();
    let mut piece = [0; 4096];
    while let Ok(size) = stream.read(&mut piece) {
        asked.extend_from_slice(&piece[..size]);
        let text = String::from_utf8_lossy(&asked);
        let is_whole = text.starts_with("GET") || text.trim_end().ends_with('}');
        if size == 0 || (is_whole && text.contains("\r\n\r\n")) {
            break;
        }
    }
    let body = serde_json::json!({ "message": { "content": said } }).to_string();
    let head = format!("HTTP/1.1 200 OK\r\ncontent-length: {}\r\n\r\n", body.len());
    drop(stream.write_all(format!("{head}{body}").as_bytes()));
}

fn a_local_model(says: &'static str) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            answers(stream, says);
        }
    });
    port
}

#[gpui_kit::test]
fn a_local_model_that_is_switched_on_words_the_commit_first(cx: &mut TestAppContext) {
    let port = a_local_model(DRAFTED);
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let steps = [
        (TraceKind::Prompt, TASK),
        (TraceKind::FileEdit, FILE),
        (TraceKind::Message, ANSWER),
    ];
    turn(&shell, &desk, AgentKind::Claude, &steps, cx);
    desk.edit(cx);
    assert_eq!(proposed(&desk, cx).unwrap().subject, DESCRIBED, "it is off");
    cx.update(|_, cx| {
        prefs::change(cx, |prefs| {
            prefs.local_model.on = true;
            prefs.local_model.port = port;
            prefs.local_model.name = "small".to_owned();
        });
    });
    turn(&shell, &desk, AgentKind::Claude, &[], cx);
    wait_until(cx, "the draft of the local model", |cx| {
        proposed(&desk, cx).is_some_and(|words| words.subject == DRAFTED)
    });
    let words = proposed(&desk, cx).unwrap();
    assert_eq!(words.request.as_deref(), Some(TASK));
    assert_eq!(committed(&desk, cx), DRAFTED);
}
