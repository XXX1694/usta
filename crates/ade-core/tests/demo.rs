#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    ActivityItem, ActivityState, AgentKind, AgentStatus, BusEvent, BusRecv, BusSubscription,
    DemoFeed, DetailLevel, EventBus, EventId, GateStatus, PermissionDecision, Project, ProjectId,
    SessionId, Surface, TaskSession, TaskState, ToolStatus, TraceEvent, TraceKind, TracePayload,
};
use tokio::time::{Instant, timeout_at};

async fn collect(subscription: &mut BusSubscription, simulated: Duration) -> Vec<BusEvent> {
    let deadline = Instant::now() + simulated;
    let mut events = Vec::new();
    loop {
        match timeout_at(deadline, subscription.recv()).await {
            Ok(BusRecv::Event(event)) => events.push(event),
            Ok(BusRecv::Lagged(skipped)) => panic!("test subscriber lagged by {skipped}"),
            Ok(BusRecv::Closed) | Err(_) => return events,
        }
    }
}

async fn feed(simulated: Duration) -> Vec<BusEvent> {
    let bus = EventBus::new(1 << 16);
    let mut subscription = bus.subscribe();
    let player = tokio::spawn(DemoFeed::new(bus).run());
    let events = collect(&mut subscription, simulated).await;
    player.abort();
    events
}

fn projects(events: &[BusEvent]) -> Vec<Arc<Project>> {
    events
        .iter()
        .filter_map(|event| match event {
            BusEvent::Project(project) => Some(Arc::clone(project)),
            _ => None,
        })
        .collect()
}

fn sessions(events: &[BusEvent]) -> Vec<Arc<TaskSession>> {
    events
        .iter()
        .filter_map(|event| match event {
            BusEvent::Session(session) => Some(Arc::clone(session)),
            _ => None,
        })
        .collect()
}

fn activities(events: &[BusEvent]) -> Vec<Arc<ActivityItem>> {
    events
        .iter()
        .filter_map(|event| match event {
            BusEvent::Activity(item) => Some(Arc::clone(item)),
            _ => None,
        })
        .collect()
}

fn traces(events: &[BusEvent]) -> Vec<Arc<TraceEvent>> {
    events
        .iter()
        .filter_map(|event| match event {
            BusEvent::Trace(trace) => Some(Arc::clone(trace)),
            _ => None,
        })
        .collect()
}

fn session_titled(events: &[BusEvent], title: &str) -> SessionId {
    sessions(events)
        .iter()
        .find(|session| session.title == title)
        .unwrap()
        .id
}

#[tokio::test(start_paused = true)]
async fn three_projects_with_different_profiles_are_announced_first() {
    let events = feed(Duration::from_secs(1)).await;
    let projects = projects(&events);

    let names: Vec<&str> = projects
        .iter()
        .map(|project| project.name.as_str())
        .collect();
    assert_eq!(names, ["harbor_app", "atlas-web", "ledger-api"]);
    assert_eq!(projects[0].surfaces, [Surface::IosSim, Surface::Android]);
    assert_eq!(projects[1].surfaces, [Surface::Web]);
    assert_eq!(projects[2].surfaces, [Surface::Runtime]);
    assert!(matches!(events[0], BusEvent::Project(_)));
}

#[tokio::test(start_paused = true)]
async fn several_sessions_run_at_once_across_projects() {
    let events = feed(Duration::from_secs(30)).await;
    let project_ids: Vec<ProjectId> = projects(&events).iter().map(|project| project.id).collect();

    let mut latest: HashMap<SessionId, Arc<TaskSession>> = HashMap::new();
    for session in sessions(&events) {
        latest.insert(session.id, session);
    }
    assert_eq!(latest.len(), 4);
    assert!(latest.values().all(|session| session.is_active()));

    let used: HashSet<ProjectId> = latest
        .values()
        .map(|session| session.project_id.unwrap())
        .collect();
    assert_eq!(used, project_ids.iter().copied().collect());

    let in_harbor = latest
        .values()
        .filter(|session| session.project_id == Some(project_ids[0]))
        .count();
    assert_eq!(in_harbor, 2);
    assert!(
        latest
            .values()
            .any(|session| session.agent == AgentKind::Codex)
    );
    assert!(latest.values().all(|session| {
        session.model.is_some() && session.context.is_some() && session.activity.is_some()
    }));
}

#[tokio::test(start_paused = true)]
async fn activity_rows_are_human_language_and_raw_events_hang_under_them() {
    let events = feed(Duration::from_secs(120)).await;
    let session = session_titled(&events, "Biometric unlock on the sign-in screen");

    let mut rows: Vec<Arc<ActivityItem>> = Vec::new();
    for item in activities(&events)
        .into_iter()
        .filter(|item| item.session_id == session)
    {
        match rows.iter_mut().find(|row| row.id == item.id) {
            Some(row) => *row = item,
            None => rows.push(item),
        }
    }
    let lines: Vec<String> = rows.iter().map(|row| row.line()).collect();
    assert_eq!(
        lines,
        [
            "Planner · split the task into 4 parts",
            "Implementer · finished the Biometrics port (1 file)",
            "Implementer · finished AuthBloc (2 files)",
            "Implementer · finished SignInScreen",
            "Implementer · added 3 bloc tests",
            "Gate · analyze passed",
            "Gate · tests failed (1 of 14)",
            "Implementer · fixed auth_bloc_test",
            "Gate · tests passed (14)",
            "Reviewer · approved the diff (5 files)",
            "QA · 3 checks passed on iPhone 17 Pro",
        ]
    );
    assert_eq!(rows[6].state, ActivityState::Failed);
    assert!(
        rows.iter()
            .enumerate()
            .all(|(ix, row)| ix == 6 || row.state == ActivityState::Done)
    );

    let raw: Vec<Arc<TraceEvent>> = traces(&events)
        .into_iter()
        .filter(|trace| trace.session_id == session && trace.level == DetailLevel::Raw)
        .collect();
    assert!(!raw.is_empty());
    let known: HashSet<_> = rows.iter().map(|row| row.id).collect();
    assert!(
        raw.iter()
            .all(|trace| trace.activity_id.is_some_and(|id| known.contains(&id)))
    );
    let auth_bloc = rows[2].id;
    let under_auth_bloc: HashSet<&str> = raw
        .iter()
        .filter(|trace| trace.activity_id == Some(auth_bloc))
        .map(|trace| trace.summary.as_str())
        .collect();
    assert_eq!(
        under_auth_bloc,
        HashSet::from([
            "Edit auth_bloc.dart (+12 −4)",
            "Edit auth_event.dart (+7 −0)"
        ])
    );
}

#[tokio::test(start_paused = true)]
async fn the_prompt_is_a_task_level_event_and_the_task_list_fills_up() {
    let events = feed(Duration::from_secs(120)).await;
    let session = session_titled(&events, "Biometric unlock on the sign-in screen");

    let first = traces(&events)
        .into_iter()
        .find(|trace| trace.session_id == session)
        .unwrap();
    assert_eq!(first.kind, TraceKind::Prompt);
    assert_eq!(first.level, DetailLevel::Task);
    assert_eq!(first.activity_id, None);

    let states: Vec<Arc<TaskSession>> = sessions(&events)
        .into_iter()
        .filter(|state| state.id == session)
        .collect();
    assert_eq!(states[0].tasks.len(), 4);
    assert_eq!(states[0].task_progress().done, 0);
    assert!(
        states
            .windows(2)
            .all(|pair| pair[0].task_progress().done <= pair[1].task_progress().done)
    );
    assert!(
        states
            .iter()
            .any(|state| state.tasks[1].state == TaskState::InProgress)
    );

    let ready = states
        .iter()
        .find(|state| state.agent_status == AgentStatus::ReadyForReview)
        .unwrap();
    assert_eq!(ready.task_progress().percent(), 100);
    assert_eq!(ready.gate_status, GateStatus::Passed);
    assert_eq!(ready.diff.files, 5);
    assert_eq!((ready.diff.added, ready.diff.removed), (84, 5));
    assert!(ready.context.unwrap().used_tokens > states[0].context.unwrap().used_tokens);
}

#[tokio::test(start_paused = true)]
async fn a_permission_request_puts_the_session_in_needs_you_until_it_is_answered() {
    let events = feed(Duration::from_secs(60)).await;
    let session = session_titled(&events, "Invoice table: sticky header and column resize");
    let states: Vec<Arc<TaskSession>> = sessions(&events)
        .into_iter()
        .filter(|state| state.id == session)
        .collect();

    let asked = states
        .iter()
        .position(|state| state.agent_status == AgentStatus::NeedsYou)
        .unwrap();
    assert_eq!(
        states[asked].attention.as_deref(),
        Some("Allow Bash: npm install @tanstack/react-virtual")
    );
    let answered = states[asked..]
        .iter()
        .find(|state| state.agent_status != AgentStatus::NeedsYou)
        .unwrap();
    assert_eq!(answered.agent_status, AgentStatus::Working);
    assert_eq!(answered.attention, None);

    let waiting: Vec<Arc<ActivityItem>> = activities(&events)
        .into_iter()
        .filter(|item| item.session_id == session && item.state == ActivityState::NeedsYou)
        .collect();
    assert_eq!(waiting.len(), 1);

    let requests: Vec<Arc<TraceEvent>> = traces(&events)
        .into_iter()
        .filter(|trace| trace.session_id == session && trace.kind == TraceKind::Permission)
        .collect();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[0].id, requests[1].id);
    assert!(matches!(
        requests[0].payload,
        TracePayload::Permission { decision: None, .. }
    ));
    assert!(matches!(
        requests[1].payload,
        TracePayload::Permission {
            decision: Some(PermissionDecision::AllowOnce),
            ..
        }
    ));
    assert!(requests[0].is_running());
    assert!(!requests[1].is_running());
}

#[tokio::test(start_paused = true)]
async fn timed_steps_are_published_running_and_then_completed_under_one_id() {
    let events = feed(Duration::from_secs(120)).await;
    let session = session_titled(&events, "Biometric unlock on the sign-in screen");

    let mut by_id: HashMap<EventId, Vec<Arc<TraceEvent>>> = HashMap::new();
    for trace in traces(&events) {
        if trace.session_id == session
            && matches!(
                trace.kind,
                TraceKind::ToolCall | TraceKind::Command | TraceKind::GateCheck
            )
        {
            by_id.entry(trace.id).or_default().push(trace);
        }
    }

    assert_eq!(by_id.len(), 7);
    for updates in by_id.values() {
        assert_eq!(updates.len(), 2);
        assert!(updates[0].is_running());
        assert!(!updates[1].is_running());
        if let TracePayload::Tool { status, output, .. } = &updates[0].payload {
            assert_eq!(*status, ToolStatus::Running);
            assert_eq!(*output, None);
        }
        if let TracePayload::Tool { status, output, .. } = &updates[1].payload {
            assert_eq!(*status, ToolStatus::Completed);
            assert!(output.is_some());
        }
    }
}

#[tokio::test(start_paused = true)]
async fn a_finished_session_ends_and_the_track_starts_its_next_job() {
    let events = feed(Duration::from_secs(400)).await;
    let first = session_titled(&events, "Currency picker remembers the last choice");
    let states: Vec<Arc<TaskSession>> = sessions(&events)
        .into_iter()
        .filter(|state| state.id == first)
        .collect();
    assert_eq!(states.last().unwrap().agent_status, AgentStatus::Done);
    assert!(!states.last().unwrap().is_active());

    let next = sessions(&events)
        .into_iter()
        .find(|state| state.title == "Trip summary shows totals per currency")
        .unwrap();
    assert_ne!(next.id, first);
    assert_eq!(next.slot, Some(2));
    assert_eq!(next.branch.as_deref(), Some("feature/trip-totals"));
}
