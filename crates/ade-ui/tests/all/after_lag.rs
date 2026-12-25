use std::io::{Read as _, Write as _};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    AgentStatus, BusEvent, BusRecv, Store, TaskSession, TimelineItem, ToolStatus, TraceEvent,
    TraceKind, TracePayload, time,
};
use ade_ui::Shell;
use ade_ui::cockpit::Cockpit;
use ade_ui::ids;
use chrono::SubsecRound as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::leaving::with_a_store;
use crate::support::wakeups::pass;
use crate::support::{cockpit, feed, frame, open, open_session, trace, wait_until, world};

const ARRIVED: usize = 40;

struct Stage {
    shell: Entity<Shell>,
    cockpit: Entity<Cockpit>,
    session: TaskSession,
}

impl Stage {
    fn told(&self, cx: &VisualTestContext) -> Vec<String> {
        self.cockpit.read_with(cx, |cockpit, _| {
            let timeline = cockpit.state().timeline(self.session.id).unwrap();
            let said = timeline.items().iter().map(|item| match item {
                TimelineItem::Text(event) => text(event),
                _ => "not a message".to_owned(),
            });
            said.collect()
        })
    }

    fn lags(&self, cx: &mut VisualTestContext) {
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.receive(vec![BusRecv::Lagged(3)], cx);
        });
        cx.executor().advance_clock(Duration::from_millis(500));
        wait_until(cx, "the store to be read", |cx| {
            self.cockpit
                .read_with(cx, |cockpit, _| cockpit.skipped_events() == 0)
        });
        frame(cx);
    }
}

fn text(event: &TraceEvent) -> String {
    match &event.payload {
        TracePayload::Text { text } => text.clone(),
        _ => event.summary.clone(),
    }
}

fn notes(session: &TaskSession, count: i64) -> Vec<TraceEvent> {
    let begin = time::now() - chrono::Duration::hours(3);
    (0..count)
        .map(|at| {
            let mut said = trace(session, TraceKind::Message, &format!("note {at}")).finished();
            said.started_at = begin + chrono::Duration::seconds(at);
            said
        })
        .collect()
}

fn names(range: impl Iterator<Item = usize>) -> Vec<String> {
    range.map(|at| format!("note {at}")).collect()
}

fn stage<'a>(
    cx: &'a mut TestAppContext,
    session: TaskSession,
    store: &Arc<Store>,
    live: &[TraceEvent],
) -> (Stage, &'a mut VisualTestContext) {
    let (project, _, _, _) = world();
    store.upsert_session(&session).unwrap();
    let (shell, cx) = open(cx, None);
    let cockpit = cockpit(&shell, cx);
    let mut events = vec![
        BusEvent::Project(Arc::new(project)),
        BusEvent::Session(Arc::new(session.clone())),
    ];
    events.extend(live.iter().cloned().map(Arc::new).map(BusEvent::Trace));
    feed(&shell, cx, events);
    cockpit.update(cx, |cockpit, cx| cockpit.use_store(store.clone(), cx));
    open_session(&shell, cx, session.id);
    frame(cx);
    let stage = Stage {
        shell,
        cockpit,
        session,
    };
    (stage, cx)
}

#[gpui_kit::test]
fn a_long_session_keeps_its_end_after_a_lag(cx: &mut TestAppContext) {
    let (_, session, _, _) = world();
    let store = Arc::new(Store::open_in_memory().unwrap());
    let events = notes(&session, 2_000);
    for event in &events {
        store.upsert_trace_event(event).unwrap();
    }
    let (stage, cx) = stage(cx, session, &store, &[]);
    let before = stage.told(cx);
    assert_eq!(before.last().map(String::as_str), Some("note 1999"));

    stage.lags(cx);
    assert_eq!(stage.told(cx), before);
    let last = ids::timeline_event(events[1_999].id);
    cx.update(|window, _| assert!(window.find(last).visible()));
}

#[gpui_kit::test]
fn what_was_missed_is_put_where_it_happened(cx: &mut TestAppContext) {
    let (_, session, _, _) = world();
    let store = Arc::new(Store::open_in_memory().unwrap());
    let events = notes(&session, 31);
    let mut unfinished = events[5].clone();
    unfinished.finished_at = None;
    unfinished.summary = "note 5, half of it".to_owned();
    for event in &events[..30] {
        store.upsert_trace_event(event).unwrap();
    }
    store.upsert_trace_event(&unfinished).unwrap();
    let live: Vec<TraceEvent> = [&events[..10], &events[15..]].concat();
    let (stage, cx) = stage(cx, session, &store, &live);
    assert_eq!(stage.told(cx), names((0..10).chain(15..31)));

    stage.lags(cx);
    assert_eq!(stage.told(cx), names(0..31));
    let last = ids::timeline_event(events[30].id);
    cx.update(|window, _| assert!(window.find(last).visible()));

    let next = trace(&stage.session, TraceKind::Message, "note 31").finished();
    let id = ids::timeline_event(next.id);
    feed(&stage.shell, cx, vec![BusEvent::Trace(Arc::new(next))]);
    assert_eq!(stage.told(cx), names(0..32));
    pass(ARRIVED, cx);
    cx.update(|window, _| assert!(window.find(id).visible()));
}

fn holds_the_database(folder: &Path) -> Child {
    let mut other = Command::new("/usr/bin/sqlite3")
        .arg(folder.join("usta.db"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let commands = b"BEGIN IMMEDIATE;\nSELECT 'held';\n";
    other.stdin.as_mut().unwrap().write_all(commands).unwrap();
    let mut said = [0_u8; 4];
    let told = other.stdout.as_mut().unwrap().read_exact(&mut said);
    told.unwrap();
    assert_eq!(&said, b"held");
    other
}

#[gpui_kit::test]
fn a_card_the_disk_has_not_taken_yet_still_comes_to_the_screen(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let scene = with_a_store();
    let (_, session, _, _) = world();
    let store = Arc::clone(&scene.stored.store);
    let (stage, cx) = stage(cx, session, &store, &[]);
    stage.cockpit.update(cx, |cockpit, _| {
        cockpit.reads_after(scene.stored.recorder.writes());
    });
    let mut other = holds_the_database(scene.folder.path());
    let missed = trace(&stage.session, TraceKind::Message, "note 0").finished();
    scene.bus.publish_trace(missed);
    stage.lags(cx);
    assert!(stage.told(cx).is_empty(), "nobody has written it yet");

    drop(other.stdin.take());
    other.wait().unwrap();
    wait_until(cx, "what was missed", |cx| {
        cx.executor().advance_clock(Duration::from_millis(100));
        stage.told(cx) == names(0..1)
    });
    scene.runtime.shutdown_background();
}

fn a_team_after_an_earlier_turn(session: &TaskSession) -> Vec<TraceEvent> {
    let edit = |path: &str| TracePayload::FileEdit {
        path: path.to_owned(),
        added: 1,
        removed: 0,
        diff: String::new(),
    };
    let launch = TracePayload::Tool {
        tool: "Agent".to_owned(),
        input: serde_json::json!({ "description": "Add sub" }),
        output: Some(r#"{"status":"async_launched","agentId":"a1"}"#.to_owned()),
        status: ToolStatus::Completed,
    };
    let text = |text: &str| TracePayload::Text {
        text: text.to_owned(),
    };
    let told = [
        (180, TraceKind::Prompt, text("Tidy up")),
        (179, TraceKind::FileEdit, edit("calc.rs")),
        (1, TraceKind::Prompt, text("Add sub")),
        (1, TraceKind::Subagent, launch),
        (1, TraceKind::FileEdit, edit("calc.rs")),
    ];
    let mut events: Vec<TraceEvent> = Vec::new();
    for (at, (ago, kind, payload)) in told.into_iter().enumerate() {
        let mut event = trace(session, kind, "Add sub").with_payload(payload);
        let after = chrono::Duration::seconds(at as i64);
        event.started_at = time::now() - chrono::Duration::minutes(ago) + after;
        event.finished_at = Some(event.started_at);
        if at == 4 {
            event.parent_id = Some(events[3].id);
        }
        events.push(event);
    }
    events
}

#[gpui_kit::test]
fn a_team_is_the_same_after_a_lag(cx: &mut TestAppContext) {
    let (_, mut session, _, _) = world();
    session.agent_status = AgentStatus::Working;
    let store = Arc::new(Store::open_in_memory().unwrap());
    let events = a_team_after_an_earlier_turn(&session);
    let missed = notes(&session, 1);
    for event in events.iter().chain(&missed) {
        store.upsert_trace_event(event).unwrap();
    }
    let (stage, cx) = stage(cx, session, &store, &events);
    let told = |stage: &Stage, cx: &VisualTestContext| {
        stage.cockpit.read_with(cx, |cockpit, _| {
            let team = cockpit.state().team(stage.session.id).unwrap();
            let picture = team.picture(time::now());
            let shared = picture.shared_files().count();
            (picture.began, picture.main.is_open(), shared)
        })
    };
    let before = told(&stage, cx);
    assert_eq!(before.0, events[2].started_at.trunc_subsecs(3));
    assert_eq!((before.1, before.2), (true, 0));
    stage.lags(cx);
    assert_eq!(told(&stage, cx), before);
}
