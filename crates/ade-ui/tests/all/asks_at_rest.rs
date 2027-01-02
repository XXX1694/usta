use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, TaskSession, TraceEvent, TraceKind, TracePayload};
use ade_ui::ids;
use ade_ui::triage::Kind;
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt as _;

use crate::support::board::says;
use crate::support::triage::{Desk, desk};
use crate::support::{cockpit, feed, frame, open_session, project, session, trace};

const REQUEST: &str = "Удали старые файлы";
const ASKS: &str = "Не стал. Что сделать **вместо этого?**";
const ASKS_YOU: &str = "Asks you";

fn said(of: &TaskSession, kind: TraceKind, text: &str) -> BusEvent {
    let said = trace(of, kind, text).with_payload(TracePayload::Text {
        text: text.to_owned(),
    });
    BusEvent::Trace(Arc::new(said.finished()))
}

fn edited(of: &TaskSession) -> TraceEvent {
    let edit = TracePayload::FileEdit {
        path: "/work/harbor/menu.js".to_owned(),
        diff: "@@ -1 +1 @@\n-a\n+b".to_owned(),
        added: 1,
        removed: 1,
    };
    trace(of, TraceKind::FileEdit, "menu.js")
        .with_payload(edit)
        .finished()
}

fn waiting(desk: &mut Desk<'_>) -> (usize, Vec<Kind>) {
    let cockpit = cockpit(&desk.shell, desk.cx);
    cockpit.read_with(desk.cx, |cockpit, _| {
        let matters = cockpit.all_that_waits().into_iter();
        let count = cockpit.state().needs_you_count();
        (count, matters.map(|matter| matter.kind).collect())
    })
}

#[gpui_kit::test]
fn an_answer_that_ends_with_a_question_waits_in_every_place(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let harbor = project("harbor");
    let mut known = session(&harbor, "Old files", AgentStatus::Idle);
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(known.clone())),
        said(&known, TraceKind::Prompt, REQUEST),
        said(&known, TraceKind::Message, "Сейчас посмотрю."),
    ];
    feed(&desk.shell, desk.cx, events);
    assert_eq!(waiting(&mut desk), (0, Vec::new()));

    let asks = said(&known, TraceKind::Message, ASKS);
    feed(&desk.shell, desk.cx, vec![asks]);
    frame(desk.cx);
    assert_eq!(waiting(&mut desk), (1, vec![Kind::Question]));
    assert!(says(desk.cx, ASKS_YOU), "the sidebar");
    assert!(
        says(desk.cx, "Не стал. Что сделать вместо этого?"),
        "the card on Home says what is asked, as it was written"
    );
    assert!(!says(desk.cx, "**"), "without the marks of its text");
    open_session(&desk.shell, desk.cx, known.id);
    frame(desk.cx);
    let waits = |desk: &mut Desk<'_>| {
        let found = |window: &gpui_kit::Window| window.try_find(ids::SESSION_WAITS).is_some();
        desk.cx.update(|window, _| found(window))
    };
    assert!(waits(&mut desk), "the chat");

    known.agent_status = AgentStatus::Working;
    known.updated_at += chrono::Duration::milliseconds(5);
    let events = vec![
        said(&known, TraceKind::Prompt, "Ничего"),
        BusEvent::Session(Arc::new(known.clone())),
    ];
    feed(&desk.shell, desk.cx, events);
    frame(desk.cx);
    assert_eq!(waiting(&mut desk), (0, Vec::new()), "the person answered");
    assert!(!waits(&mut desk));
}

#[gpui_kit::test]
fn a_question_is_read_on_home_also_while_many_wait(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let harbor = project("harbor");
    let long = format!("{} or that one?", "This one ".repeat(20));
    let asking = [
        ("Prices", "Which one?"),
        ("Names", "Which name?"),
        ("Ports", &long),
    ];
    let mut events = vec![BusEvent::Project(Arc::new(harbor.clone()))];
    for (title, asks) in asking {
        let known = session(&harbor, title, AgentStatus::Idle);
        events.push(BusEvent::Session(Arc::new(known.clone())));
        events.push(said(&known, TraceKind::Prompt, REQUEST));
        events.push(said(&known, TraceKind::Message, asks));
    }
    feed(&desk.shell, desk.cx, events);
    frame(desk.cx);
    assert_eq!(waiting(&mut desk).0, 3);
    let told = ["Which one?", "Which name?"].map(|asks| says(desk.cx, asks));
    assert!(told.iter().all(|is_told| *is_told), "{told:?}");
}

#[gpui_kit::test]
fn a_question_before_more_work_asks_nobody(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let harbor = project("harbor");
    let known = session(&harbor, "Prices", AgentStatus::Idle);
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(known.clone())),
        said(&known, TraceKind::Prompt, REQUEST),
        said(&known, TraceKind::Message, "Почему так?"),
        BusEvent::Trace(Arc::new(edited(&known))),
        said(&known, TraceKind::Message, "Исправил."),
    ];
    feed(&desk.shell, desk.cx, events);
    frame(desk.cx);
    assert_eq!(waiting(&mut desk).0, 0);
    assert!(!says(desk.cx, ASKS_YOU));
}
