use std::path::PathBuf;
use std::sync::Arc;

use chrono::{NaiveTime, Weekday};
use serde_json::{Value, json};

use super::*;
use crate::activity::ActivityItem;
use crate::asked::AskedKind;
use crate::change::SessionChange;
use crate::checkpoint::{Checkpoint, CheckpointNews, GoBack, Moment};
use crate::forge::{Followed, MendAsk, MendStand, Mending, Repo, Wait};
use crate::guest::{Guest, GuestAsk, GuestStart, GuestWish};
use crate::handoff::HandoffPacket;
use crate::ids::{RoutineId, SessionId, VariantGroupId};
use crate::lack::Lack;
use crate::project::Project;
use crate::proof::Proof;
use crate::queue::{
    Facts, Morning, QueueDraft, QueueReason, QueueRules, QueuedTask, Routine, RoutineDays,
    RoutineDraft,
};
use crate::reply::UserReply;
use crate::session::{Stage, TaskSession};
use crate::spent::AgentSpent;
use crate::time;
use crate::trace::{PermissionDecision, ToolStatus, TraceEvent, TraceKind, TracePayload};
use crate::variants::{VariantDraft, VariantGroup, VariantsDraft};
use crate::whisper::Whisper;

const KINDS: [&str; 26] = [
    "activity",
    "agent_spent",
    "change",
    "checkpoint",
    "forge",
    "go_back",
    "guest",
    "handoff",
    "mending",
    "mends",
    "project",
    "project_removed",
    "proof",
    "queue_morning",
    "queue_routine",
    "queue_routine_removed",
    "queue_state",
    "queue_task",
    "queue_task_removed",
    "reply",
    "session",
    "session_deleted",
    "trace",
    "variants",
    "variants_gone",
    "whisper",
];

fn name(event: &BusEvent) -> &'static str {
    match event {
        BusEvent::Trace(_) => "trace",
        BusEvent::Session(_) => "session",
        BusEvent::Handoff(_) => "handoff",
        BusEvent::Project(_) => "project",
        BusEvent::ProjectRemoved(_) => "project_removed",
        BusEvent::SessionDeleted(_) => "session_deleted",
        BusEvent::Activity(_) => "activity",
        BusEvent::Reply(_) => "reply",
        BusEvent::Checkpoint(..) => "checkpoint",
        BusEvent::GoBack(_) => "go_back",
        BusEvent::Guest(_) => "guest",
        BusEvent::Proof(_) => "proof",
        BusEvent::AgentSpent(..) => "agent_spent",
        BusEvent::Whisper(..) => "whisper",
        BusEvent::Forge(..) => "forge",
        BusEvent::Mends(..) => "mends",
        BusEvent::Mending(..) => "mending",
        BusEvent::Change(..) => "change",
        BusEvent::QueueTask(_) => "queue_task",
        BusEvent::QueueTaskRemoved(_) => "queue_task_removed",
        BusEvent::QueueState(_) => "queue_state",
        BusEvent::QueueMorning(_) => "queue_morning",
        BusEvent::Variants(_) => "variants",
        BusEvent::VariantsGone(_) => "variants_gone",
        BusEvent::QueueRoutine(_) => "queue_routine",
        BusEvent::QueueRoutineRemoved(_) => "queue_routine_removed",
    }
}

fn one_of_each() -> Vec<BusEvent> {
    let session = TaskSession::new("Checkout totals", "Fix the rounding", "/work/harbor_app");
    let id = session.id;
    let project = Project::new("harbor_app", "/work/harbor_app");
    let now = time::now();
    let row = TraceEvent::new(
        id,
        Stage::Direct,
        "claude",
        TraceKind::ToolCall,
        "Read cart.rs",
    )
    .with_payload(TracePayload::Tool {
        tool: "Read".to_owned(),
        input: json!({ "file_path": "/work/harbor_app/cart.rs", "limit": 40 }),
        output: Some("fn total() {}\n\u{1b}[31m\0".to_owned()),
        status: ToolStatus::Completed,
    });
    let mut proof = Proof::begins(id, "Fix the rounding", now);
    proof.helpers = 1;
    proof.said = Some("Готово 🦀".to_owned());
    proof.changed_at = Some(now);
    proof.head = Some("4f1c".to_owned());
    let point = Checkpoint {
        id: "4f1".to_owned(),
        note: "Before the turn".to_owned(),
        taken_at: now,
        left_out: vec!["target".to_owned()],
        late: false,
        moment: Moment::After,
    };
    let reply = UserReply::Permission {
        session_id: id,
        request_id: "request-1".to_owned(),
        decision: PermissionDecision::AllowOnce,
        reason: None,
    };
    let draft = QueueDraft::new(project.id, "Fix the rounding");
    let mut queued = QueuedTask::new(draft.clone(), 1, now);
    let nine = NaiveTime::from_hms_opt(9, 0, 0).unwrap();
    let days = RoutineDays::On(Weekday::Mon);
    let draft = RoutineDraft {
        task: draft,
        days,
        clock: nine,
    };
    let routine = Routine::new(RoutineId::new(), draft, now);
    queued.reason = Some(QueueReason::AfterTask(queued.id));
    let facts = Facts {
        runs: &[],
        proofs: vec![proof.clone()],
        private_files: vec![".env".to_owned()],
        was_alone: true,
        without_a_phone: None,
        left_a_command: false,
        without_a_base: false,
        changed_nothing: true,
        said: Some("Two packages are old.".to_owned()),
    };
    let morning = Morning::of(&queued, facts, now);
    let each = [VariantDraft::default(), VariantDraft::default()];
    let tried = VariantsDraft::new(project.id, "Fix the rounding", each);
    let base = ("7c2e91a".to_owned(), Some("main".to_owned()));
    let (group, _) = VariantGroup::of(VariantGroupId::new(), &tried, base, 0, now);
    let shop = Repo::at("git@github.com:harbor/app.git").unwrap();
    let mut followed = Followed::found(&shop.pr(42), "feature/splits");
    followed.lack = Some(Lack::Limited { until: Some(now) });
    let mending = Mending {
        pr: shop.pr(42),
        head: Some("3f9c2ab7".to_owned()),
        stand: MendStand::Waits(Wait::Plan(now)),
    };
    vec![
        BusEvent::QueueMorning(Arc::new(morning)),
        BusEvent::VariantsGone(group.id),
        BusEvent::Variants(Arc::new(group)),
        BusEvent::QueueRoutineRemoved(routine.id),
        BusEvent::QueueRoutine(Arc::new(routine)),
        BusEvent::QueueTaskRemoved(queued.id),
        BusEvent::QueueTask(Arc::new(queued)),
        BusEvent::QueueState(Arc::new(QueueRules::default())),
        BusEvent::ProjectRemoved(project.id),
        BusEvent::Project(Arc::new(project)),
        BusEvent::Session(Arc::new(session)),
        BusEvent::Trace(Arc::new(row)),
        BusEvent::Handoff(Arc::new(HandoffPacket::new(
            id,
            Stage::Direct,
            Stage::Direct,
            "Fix the rounding",
        ))),
        BusEvent::Activity(Arc::new(ActivityItem::new(id, "claude", "Reading cart.rs"))),
        BusEvent::Reply(Arc::new(reply)),
        BusEvent::Checkpoint(id, Arc::new(CheckpointNews::Taken(point))),
        BusEvent::GoBack(Arc::new(GoBack {
            session_id: id,
            checkpoint: "4f1".to_owned(),
            seen: Some("9c2".to_owned()),
            leave: vec!["src/cart.rs".to_owned()],
        })),
        BusEvent::Guest(Arc::new(GuestAsk {
            session: id,
            wish: GuestWish::Begin(Box::new(GuestStart {
                guest: Guest::named("gemini", "Gemini CLI").always_asking(true),
                folder: PathBuf::from("/work/harbor_app"),
                shell: PathBuf::from("/bin/zsh"),
                conversation: Some("c0de".to_owned()),
                tools: None,
                env: vec![("PORT".to_owned(), "5174".to_owned())],
            })),
        })),
        BusEvent::Proof(Arc::new(proof)),
        BusEvent::AgentSpent(id, Arc::new(AgentSpent::default())),
        BusEvent::Mends(id, Arc::new(MendAsk::On(mending.pr.clone()))),
        BusEvent::Mending(id, Some(Arc::new(mending))),
        BusEvent::Whisper(
            id,
            Arc::new(Whisper {
                agent: "a3b2".to_owned(),
                text: "heron".to_owned(),
            }),
        ),
        BusEvent::Forge(id, Some(Arc::new(followed))),
        BusEvent::Change(id, Arc::new(SessionChange::Model("Opus".to_owned()))),
        BusEvent::SessionDeleted(id),
    ]
}

#[test]
fn every_event_comes_through_the_wire_whole() {
    let events = one_of_each();
    let mut names: Vec<&str> = events.iter().map(name).collect();
    names.sort_unstable();
    assert_eq!(names, KINDS, "one of each");
    for event in &events {
        let written = write(event).unwrap();
        assert!(!written.contains(&b'\n'), "one event, one line");
        let read = read(&written).unwrap();
        assert_eq!(name(&read), name(event));
        assert_eq!(format!("{read:?}"), format!("{event:?}"));
    }
}

#[test]
fn what_a_newer_usta_says_is_passed_over_or_read_without_the_news() {
    let id = SessionId::new();
    let newer = json!({ "event": "queue_moved", "of": { "task": 4 } });
    let newer = serde_json::to_vec(&newer).unwrap();
    assert!(matches!(read(&newer), Err(Unread::Unknown { event, .. }) if event == "queue_moved"));

    let mut session = TaskSession::new("One", "", "/work");
    session.id = id;
    let mut said: Value = serde_json::to_value(BusEvent::Session(Arc::new(session))).unwrap();
    said["of"]["mood"] = json!("calm");
    said["since"] = json!(7);
    let said = serde_json::to_vec(&said).unwrap();
    assert!(matches!(read(&said), Ok(BusEvent::Session(session)) if session.id == id));

    for broken in [
        "",
        "7",
        "{}",
        "{\"event\":\"session\",\"of\":{}}",
        "{\"event\":\"trace\"",
    ] {
        assert!(
            matches!(read(broken.as_bytes()), Err(Unread::Broken(_))),
            "{broken}"
        );
    }
}

#[test]
fn a_new_word_inside_a_known_event_is_no_breakdown() {
    let told = std::fs::read_to_string(kept()).unwrap();
    let of = |kind: &str| -> Value {
        let mut all = told
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).unwrap());
        all.find(|said| said["event"] == kind).unwrap()
    };
    let news = [
        ("trace", "/of/kind", json!("queue")),
        ("trace", "/of/payload", json!({ "type": "queue", "at": 1 })),
        ("session", "/of/agent_status", json!("asleep")),
        ("session", "/of/agent", json!("gemini")),
        ("reply", "/of/type", json!("later")),
        ("reply", "/of/decision", json!("allow_for_an_hour")),
        ("checkpoint", "/of/1/type", json!("folded")),
        ("change", "/of/1/type", json!("painted")),
        ("queue_task", "/of/step", json!("dreaming")),
        ("queue_task", "/of/reason", json!({ "why": "rain" })),
    ];
    for (kind, place, word) in news {
        let mut said = of(kind);
        *said.pointer_mut(place).unwrap() = word;
        let read = read(&serde_json::to_vec(&said).unwrap());
        assert!(
            matches!(&read, Err(Unread::Unknown { event, .. }) if event == kind),
            "{kind} {place}: {read:?}"
        );
    }
    let mut said = of("session");
    said["of"]["title"] = json!(7);
    let read = read(&serde_json::to_vec(&said).unwrap());
    assert!(matches!(read, Err(Unread::Broken(_))), "{read:?}");
}

#[test]
fn a_card_shows_the_same_command_beyond_the_wire_and_the_store_still_never_sees_it() {
    let asked = Asked::new(AskedKind::Command, "run ******").never_saving("run hunter2");
    let payload = TracePayload::Permission {
        request_id: "1".to_owned(),
        tool: "Bash".to_owned(),
        detail: "run ******".to_owned(),
        asked: Some(asked),
        decision: None,
        settled: None,
    };
    let row = TraceEvent::new(
        SessionId::new(),
        Stage::Direct,
        "claude",
        TraceKind::Permission,
        "",
    )
    .with_payload(payload);
    let stored = serde_json::to_string(&row).unwrap();
    assert!(!stored.contains("hunter2"));
    let written = write(&BusEvent::Trace(Arc::new(row))).unwrap();
    let Ok(BusEvent::Trace(read)) = read(&written) else {
        panic!("a card is read");
    };
    let TracePayload::Permission {
        asked: Some(asked), ..
    } = &read.payload
    else {
        panic!("it is a card");
    };
    assert_eq!(asked.shown(), "run hunter2");
    assert_eq!(serde_json::to_string(&*read).unwrap(), stored);
}

fn kept() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/wire/1.jsonl")
}

#[test]
fn what_the_first_host_said_is_still_read() {
    let told = std::fs::read_to_string(kept()).unwrap();
    let mut names = Vec::new();
    for line in told.lines() {
        let event = read(line.as_bytes()).unwrap_or_else(|error| panic!("{error:?}: {line}"));
        names.push(name(&event));
    }
    names.sort_unstable();
    assert_eq!(names, KINDS);
}
