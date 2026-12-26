use std::fs;
use std::sync::Arc;

use ade_core::veil::Values;
use ade_core::{
    AgentStatus, BusEvent, Cause, EventBus, PermissionDecision, ProjectId, QueueDraft, QueueReason,
    QueuedTask, SessionChange, Store, TaskCheck, TaskSession, TraceEvent, TraceKind, TracePayload,
    Trouble, UserReply, spawn_recorder, time,
};
use serde_json::json;
use tempfile::TempDir;

const MARK: &str = "USTA_LEAK_7f3a9c";

fn hiding() -> (EventBus, TempDir) {
    let folder = tempfile::tempdir().unwrap();
    let bus = EventBus::default();
    let env = format!("API_KEY={MARK}\nNAME=shop\n");
    bus.hides(folder.path(), Values::written_in([env]));
    (bus, folder)
}

fn trace(session: &TaskSession, summary: &str, payload: TracePayload) -> TraceEvent {
    TraceEvent::new(
        session.id,
        session.stage,
        "claude",
        TraceKind::Command,
        summary,
    )
    .with_payload(payload)
    .finished()
}

fn everything_with_the_mark(session: &TaskSession) -> Vec<TracePayload> {
    let key = format!("API_KEY={MARK}");
    vec![
        TracePayload::Command {
            command: "printenv; echo $API_KEY".to_owned(),
            exit_code: Some(0),
            output: format!("{key}\nNAME=shop\n{MARK}\n"),
        },
        TracePayload::Tool {
            tool: "Read".to_owned(),
            input: json!({ "file_path": "/work/shop/.env" }),
            output: Some(format!("1\t{key}")),
            status: Default::default(),
        },
        TracePayload::Tool {
            tool: "Write".to_owned(),
            input: json!({ "file_path": "/work/shop/.env", "content": "NEW_KEY=made-just-now" }),
            output: None,
            status: Default::default(),
        },
        TracePayload::FileEdit {
            path: "/work/shop/.env".to_owned(),
            added: 1,
            removed: 1,
            diff: "-OLD=made-long-ago\n+NEW_KEY=made-just-now".to_owned(),
        },
        TracePayload::Text {
            text: format!("the server said: bad key {MARK} for {}", session.title),
        },
    ]
}

#[tokio::test(flavor = "multi_thread")]
async fn the_store_never_holds_the_mark() {
    let (bus, folder) = hiding();
    let file = folder.path().join("usta.db");
    let store = Arc::new(Store::open(&file).unwrap());
    let recorder = spawn_recorder(Arc::clone(&store), bus.record());
    let mut session = TaskSession::new("shop", format!("use {MARK}"), "/work/shop");
    session.activity = Some(format!("echo {MARK}"));
    bus.publish_session(session.clone());
    for payload in everything_with_the_mark(&session) {
        bus.publish_trace(trace(&session, &format!("run {MARK}"), payload));
    }
    recorder.flush().await;
    assert_eq!(store.trace_events(session.id).unwrap().len(), 5);
    let beside = ["usta.db", "usta.db-wal"].map(|name| folder.path().join(name));
    for place in beside {
        let bytes = fs::read(&place).unwrap_or_default();
        for secret in [MARK, "made-just-now", "made-long-ago"] {
            let holds = bytes
                .windows(secret.len())
                .any(|part| part == secret.as_bytes());
            assert!(!holds, "{} holds {secret}", place.display());
        }
    }
    assert!(
        store
            .find_spoken("USTA_LEAK_7f3a9c", 20)
            .unwrap()
            .is_empty()
    );
    assert!(!store.find_spoken("server", 20).unwrap().is_empty());
    let kept = store.session(session.id).unwrap().unwrap();
    assert_eq!(kept.project_root, session.project_root);
    assert_eq!(kept.prompt, "use <key>");
}

#[test]
fn what_a_person_answers_goes_to_the_agent_as_it_is() {
    let (bus, _folder) = hiding();
    let session = TaskSession::new("shop", "", "/work/shop");
    let mut heard = bus.queue(|event| matches!(event, BusEvent::Reply(_)));
    bus.publish_reply(UserReply::Permission {
        session_id: session.id,
        request_id: "1".to_owned(),
        decision: PermissionDecision::AllowOnce,
        reason: Some(format!("use {MARK}")),
    });
    let Some(BusEvent::Reply(reply)) = heard.try_recv() else {
        panic!("the reply was not heard");
    };
    assert!(format!("{reply:?}").contains(MARK));
}

#[test]
fn what_an_agent_reads_in_a_file_for_it_is_told_without_its_contents() {
    let (bus, folder) = hiding();
    let session = TaskSession::new("Shop", "", folder.path());
    let mut heard = bus.subscribe();
    let file = format!("/data/given/{}/log-of-db.txt", session.id);
    let line = "ERROR no route to db";
    for payload in [
        TracePayload::Tool {
            tool: "Read".to_owned(),
            input: json!({ "file_path": file }),
            output: Some(line.to_owned()),
            status: Default::default(),
        },
        TracePayload::Command {
            command: format!("cat '{file}'"),
            exit_code: Some(0),
            output: line.to_owned(),
        },
    ] {
        let event = trace(&session, "Read the log of db", payload);
        bus.publish(BusEvent::Trace(Arc::new(event)));
        let told = format!("{:?}", heard.try_recv().unwrap());
        assert!(told.contains("log-of-db.txt"), "{told}");
        assert!(!told.contains(line), "{told}");
    }
}

#[test]
fn a_file_that_changed_is_learned_again() {
    let (bus, folder) = hiding();
    let session = TaskSession::new("shop", "", "/work/shop");
    let mut heard = bus.queue(|event| matches!(event, BusEvent::Trace(_)));
    let mut says = |text: &str| {
        let payload = TracePayload::Text {
            text: text.to_owned(),
        };
        bus.publish_trace(trace(&session, "said", payload));
        match heard.try_recv() {
            Some(BusEvent::Trace(event)) => match &event.payload {
                TracePayload::Text { text } => text.clone(),
                other => panic!("{other:?}"),
            },
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(says(MARK), "<key>");
    assert_eq!(says("second-9f3c"), "second-9f3c");
    let again = Values::written_in(["API_KEY=second-9f3c".to_owned()]);
    bus.hides(folder.path(), again);
    assert_eq!(says("second-9f3c"), "<key>");
    assert_eq!(says(MARK), MARK, "it is no secret of this project any more");
}

#[test]
fn what_a_window_changes_at_the_host_is_hidden_on_its_way_and_in_the_session() {
    let (bus, _folder) = hiding();
    let session = TaskSession::new("shop", "", "/work/shop");
    let mut heard = bus.queue(|_| true);
    let trouble = Trouble::new(Cause::Crashed { code: 1 }).with_words(format!("bad key {MARK}"));
    let change = SessionChange::Settled {
        status: AgentStatus::Failed,
        note: format!("ended with {MARK}").into(),
        trouble: Some(trouble),
    };
    let changed = change.on(&session).unwrap();
    bus.publish(BusEvent::Change(session.id, Arc::new(change)));
    bus.publish_made(|| Some(BusEvent::Session(Arc::new(changed))));
    let root = SessionChange::Root("/work/shop".into());
    bus.publish(BusEvent::Change(session.id, Arc::new(root.clone())));
    for _ in 0..2 {
        let told = format!("{:?}", heard.try_recv().unwrap());
        assert!(told.contains("<key>") && !told.contains(MARK), "{told}");
    }
    let Some(BusEvent::Change(_, moved)) = heard.try_recv() else {
        panic!("the move was not heard");
    };
    assert_eq!(*moved, root);
}

#[test]
fn why_a_task_failed_is_hidden_and_what_the_person_wrote_is_not() {
    let (bus, _folder) = hiding();
    let mut heard = bus.queue(|_| true);
    let draft = QueueDraft {
        check: TaskCheck::Own(format!("curl -H {MARK}")),
        ..QueueDraft::new(ProjectId::new(), format!("use {MARK}"))
    };
    let mut task = QueuedTask::new(draft, 0, time::now());
    task.reason = Some(QueueReason::Setup(format!("bad key {MARK}")));
    bus.publish(BusEvent::QueueTask(Arc::new(task.clone())));
    let Some(BusEvent::QueueTask(told)) = heard.try_recv() else {
        panic!("the task was not heard");
    };
    assert_eq!(
        told.reason,
        Some(QueueReason::Setup("bad key <key>".to_owned()))
    );
    assert_eq!((&told.text, &told.check), (&task.text, &task.check));
}
