use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    AgentStatus, BusEvent, BusRecv, EventId, GateStatus, PermissionDecision, Standing, TaskSession,
    TraceEvent, TraceKind, TracePayload, time,
};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext};

use crate::pages::{Chat, chat_that, launch, spoken};
use crate::support::{feed, frame, trace};

const FILES: usize = 20;

fn card(of: &TaskSession) -> TraceEvent {
    trace(of, TraceKind::Permission, "Bash asks").with_payload(TracePayload::Permission {
        request_id: "left".to_owned(),
        tool: "Bash".to_owned(),
        detail: "make".to_owned(),
        asked: None,
        decision: None,
        settled: None,
    })
}

fn running(of: &TaskSession) -> TraceEvent {
    trace(of, TraceKind::Command, "make").with_payload(TracePayload::Command {
        command: "make".to_owned(),
        exit_code: None,
        output: String::new(),
    })
}

fn path(file: usize) -> String {
    format!("src/total_{file}.rs")
}

fn edit(of: &TaskSession, file: usize) -> TraceEvent {
    trace(of, TraceKind::FileEdit, "Edited a file").with_payload(TracePayload::FileEdit {
        path: path(file),
        added: 1,
        removed: 1,
        diff: "@@ -1 +1 @@\n-one\n+two\n".to_owned(),
    })
}

fn check(of: &TaskSession) -> TraceEvent {
    trace(of, TraceKind::GateCheck, "tests").with_payload(TracePayload::Gate {
        check: "tests".to_owned(),
        command: "cargo test".to_owned(),
        status: GateStatus::Failed,
        output: "1 failed".to_owned(),
        ended: None,
    })
}

fn after_a_lag(chat: &Chat, cx: &mut VisualTestContext) {
    let missed = spoken(&chat.session, TraceKind::Message, "missed".to_owned());
    let missed = BusEvent::Trace(Arc::new(missed));
    chat.store.record(&[missed]).unwrap();
    chat.cockpit.update(cx, |cockpit, cx| {
        cockpit.receive(vec![BusRecv::Lagged(1)], cx);
    });
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    frame(cx);
}

fn runs(chat: &Chat, event: EventId, cx: &mut VisualTestContext) -> bool {
    chat.cockpit.read_with(cx, |cockpit, _| {
        let told = cockpit.state().timeline(chat.session.id).unwrap();
        told.event(event).expect("it is read").is_running()
    })
}

fn asks(chat: &Chat, cx: &mut VisualTestContext) -> bool {
    chat.cockpit
        .read_with(cx, |cockpit, _| cockpit.has_open_card(chat.session.id))
}

#[gpui_kit::test]
fn what_a_crash_left_open_stays_closed_when_it_is_read_back(cx: &mut TestAppContext) {
    let mut left = Vec::new();
    let (chat, cx) = chat_that(
        AgentStatus::Idle,
        |of| {
            let asked = spoken(of, TraceKind::Prompt, "first".to_owned());
            let events = vec![asked, card(of), running(of)];
            left.extend(events[1..].iter().map(|event| event.id));
            events
        },
        cx,
    );
    assert!(!asks(&chat, cx));
    chat.goes_to_the_beginning(cx);
    let is_quiet = |cx: &mut VisualTestContext| {
        !asks(&chat, cx) && left.iter().all(|event| !runs(&chat, *event, cx))
    };
    assert!(is_quiet(cx), "nobody can answer it any more");
    after_a_lag(&chat, cx);
    assert!(is_quiet(cx), "and not after a lag");
    chat.cockpit.read_with(cx, |cockpit, _| {
        let told = cockpit.state().timeline(chat.session.id).unwrap();
        let card = told.event(left[0]).unwrap();
        assert!(matches!(
            card.payload,
            TracePayload::Permission {
                decision: Some(PermissionDecision::Cancelled),
                ..
            }
        ));
    });
}

#[gpui_kit::test]
fn an_agent_of_an_earlier_run_does_not_ask_again_after_a_lag(cx: &mut TestAppContext) {
    let mut agent = None;
    let (chat, cx) = chat_that(
        AgentStatus::Working,
        |of| {
            let launched = launch(of, "Add the button");
            agent = Some(launched.id);
            let mut asked = card(of);
            asked.parent_id = agent;
            let first = spoken(of, TraceKind::Prompt, "first".to_owned());
            vec![first, launched, asked]
        },
        cx,
    );
    let standing = |cx: &mut VisualTestContext| {
        chat.cockpit.read_with(cx, |cockpit, _| {
            let picture = cockpit.team().unwrap().picture(time::now());
            let mut members = picture.members.iter();
            let member = members.find(|member| member.key() == agent);
            member.expect("Team knows the agent").standing()
        })
    };
    let before = standing(cx);
    assert_ne!(before, Standing::AsksYou);
    after_a_lag(&chat, cx);
    assert_eq!(standing(cx), before);
}

#[gpui_kit::test]
fn what_this_run_began_still_runs_when_it_is_read_back(cx: &mut TestAppContext) {
    let (chat, cx) = chat_that(AgentStatus::Working, |_| Vec::new(), cx);
    let began = time::now();
    let make = running(&chat.session).with_timestamps(began, None);
    let mut told = vec![make.clone()];
    told.extend(
        (0..1_700)
            .map(|number| spoken(&chat.session, TraceKind::Message, format!("later {number}"))),
    );
    let told: Vec<_> = told
        .into_iter()
        .map(|event| BusEvent::Trace(Arc::new(event)))
        .collect();
    chat.store.record(&told).unwrap();
    feed(&chat.shell, cx, told);
    frame(cx);
    let knows = |cx: &mut VisualTestContext| {
        chat.cockpit.read_with(cx, |cockpit, _| {
            let told = cockpit.state().timeline(chat.session.id).unwrap();
            told.event(make.id).is_some()
        })
    };
    assert!(!knows(cx), "it is out of memory");
    chat.goes_to_the_beginning(cx);
    assert!(runs(&chat, make.id, cx));
}

#[gpui_kit::test]
fn changes_without_git_know_the_files_before_the_page(cx: &mut TestAppContext) {
    let (chat, cx) = chat_that(
        AgentStatus::Done,
        |of| {
            let edits = (0..FILES).map(|file| edit(of, file));
            edits.chain([check(of)]).collect()
        },
        cx,
    );
    let files = |cx: &mut VisualTestContext| {
        chat.cockpit.read_with(cx, |cockpit, _| {
            let told = cockpit.state().timeline(chat.session.id).unwrap();
            let changes = told.file_changes().into_iter();
            changes
                .map(|change| (change.path, change.added, change.hunks.len()))
                .collect::<Vec<_>>()
        })
    };
    let all: Vec<_> = (0..FILES).map(|file| (path(file), 1, 1)).collect();
    assert!(chat.has_earlier(cx));
    assert_eq!(files(cx), all);
    let first = ids::changed_file(&path(0));
    assert!(cx.update(|window, _| window.try_find(first).is_some()));
    let checks = |cx: &mut VisualTestContext| {
        chat.cockpit.read_with(cx, |cockpit, _| {
            let told = cockpit.state().timeline(chat.session.id).unwrap();
            told.checks().count()
        })
    };
    assert_eq!(checks(cx), 1);
    chat.goes_to_the_beginning(cx);
    assert_eq!(files(cx), all, "no file is counted twice");
    assert_eq!(checks(cx), 1);
}
