#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    AgentStatus, BusEvent, BusRecv, BusSubscription, Command, CommandSender, DemoPlayer, DiffStat,
    EventBus, EventId, GateStatus, PermissionMode, Stage, TaskSession, ToolStatus, TraceEvent,
    TraceKind, TracePayload, command_channel,
};
use tokio::time::{Instant, timeout_at};

struct Harness {
    subscription: BusSubscription,
    commands: CommandSender,
}

fn start() -> Harness {
    let bus = EventBus::new(8192);
    let subscription = bus.subscribe();
    let (commands, receiver) = command_channel();
    tokio::spawn(DemoPlayer::new(bus, receiver, "/tmp/harbor_app").run());
    Harness {
        subscription,
        commands,
    }
}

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

fn traces(events: &[BusEvent]) -> Vec<Arc<TraceEvent>> {
    events
        .iter()
        .filter_map(|event| match event {
            BusEvent::Trace(trace) => Some(Arc::clone(trace)),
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

fn first_task(events: &[BusEvent]) -> Vec<BusEvent> {
    let first_id = sessions(events)[0].id;
    events
        .iter()
        .filter(|event| match event {
            BusEvent::Trace(trace) => trace.session_id == first_id,
            BusEvent::Session(session) => session.id == first_id,
            BusEvent::Handoff(packet) => packet.session_id == first_id,
            _ => false,
        })
        .cloned()
        .collect()
}

#[tokio::test(start_paused = true)]
async fn a_task_walks_the_pipeline_and_a_failed_gate_loops_back_without_waking_the_reviewer() {
    let mut harness = start();
    let events = first_task(&collect(&mut harness.subscription, Duration::from_secs(70)).await);
    let traces = traces(&events);

    let entered: Vec<Stage> = traces
        .iter()
        .filter_map(|trace| match trace.payload {
            TracePayload::Transition { to, .. } => Some(to),
            _ => None,
        })
        .collect();
    assert_eq!(
        entered,
        [
            Stage::Planner,
            Stage::Implementer,
            Stage::Gate,
            Stage::Implementer,
            Stage::Gate,
            Stage::Reviewer,
            Stage::Qa,
        ]
    );

    let failed_at = traces
        .iter()
        .position(|trace| {
            matches!(
                trace.payload,
                TracePayload::Gate {
                    status: GateStatus::Failed,
                    ..
                }
            )
        })
        .unwrap();
    let passed_after = traces
        .iter()
        .rposition(|trace| {
            matches!(
                trace.payload,
                TracePayload::Gate {
                    status: GateStatus::Passed,
                    ..
                }
            )
        })
        .unwrap();
    assert!(failed_at < passed_after);
    assert!(
        traces[failed_at..passed_after]
            .iter()
            .all(|trace| !matches!(trace.stage, Stage::Reviewer | Stage::Qa))
    );

    assert_eq!(traces[0].kind, TraceKind::Prompt);
    assert!(traces.iter().any(|trace| {
        trace.kind == TraceKind::DeviceAction && trace.summary == "AXe tap \"Use Face ID\""
    }));
    assert!(traces.iter().any(|trace| {
        trace.kind == TraceKind::FileEdit && trace.summary == "Edit auth_bloc.dart (+12 −4)"
    }));
}

#[tokio::test(start_paused = true)]
async fn timed_steps_are_published_running_and_then_completed_under_one_id() {
    let mut harness = start();
    let events = first_task(&collect(&mut harness.subscription, Duration::from_secs(70)).await);

    let mut by_id: HashMap<EventId, Vec<Arc<TraceEvent>>> = HashMap::new();
    for trace in traces(&events) {
        if matches!(
            trace.kind,
            TraceKind::ToolCall | TraceKind::Command | TraceKind::GateCheck
        ) {
            by_id.entry(trace.id).or_default().push(trace);
        }
    }

    assert_eq!(by_id.len(), 9);
    for updates in by_id.values() {
        assert_eq!(updates.len(), 2);
        assert!(updates[0].is_running());
        assert!(!updates[1].is_running());
        assert!(updates[1].duration().is_some());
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
async fn session_state_follows_the_run() {
    let mut harness = start();
    let events = first_task(&collect(&mut harness.subscription, Duration::from_secs(70)).await);
    let sessions = sessions(&events);

    let first = &sessions[0];
    assert_eq!(first.stage, Stage::Planner);
    assert_eq!(first.agent_status, AgentStatus::Working);
    assert_eq!(first.branch.as_deref(), Some("feature/biometric-unlock"));

    assert!(sessions.iter().any(|session| {
        session.agent_status == AgentStatus::GateFailed && session.gate_status == GateStatus::Failed
    }));

    let last = sessions.last().unwrap();
    assert_eq!(last.stage, Stage::Qa);
    assert_eq!(last.agent_status, AgentStatus::ReadyForReview);
    assert_eq!(last.gate_status, GateStatus::Passed);
    assert_eq!(
        last.diff,
        DiffStat {
            added: 22,
            removed: 5,
            files: 3
        }
    );

    let handoffs = events
        .iter()
        .filter(|event| matches!(event, BusEvent::Handoff(_)))
        .count();
    assert_eq!(handoffs, 4);
}

#[tokio::test(start_paused = true)]
async fn pause_stops_the_stream_until_resume() {
    let mut harness = start();
    let before = collect(&mut harness.subscription, Duration::from_secs(5)).await;
    assert!(!before.is_empty());

    harness.commands.send(Command::Pause).unwrap();
    let on_pause = collect(&mut harness.subscription, Duration::from_secs(30)).await;
    let paused_sessions = sessions(&on_pause);
    assert_eq!(
        paused_sessions.last().unwrap().agent_status,
        AgentStatus::Paused
    );
    assert!(
        collect(&mut harness.subscription, Duration::from_secs(120))
            .await
            .is_empty()
    );

    harness.commands.send(Command::Resume).unwrap();
    let after = collect(&mut harness.subscription, Duration::from_secs(10)).await;
    assert_ne!(sessions(&after)[0].agent_status, AgentStatus::Paused);
    assert!(!traces(&after).is_empty());
}

#[tokio::test(start_paused = true)]
async fn prompt_and_permission_commands_take_effect() {
    let mut harness = start();
    collect(&mut harness.subscription, Duration::from_secs(2)).await;

    harness
        .commands
        .send(Command::SetPermissionMode(PermissionMode::Plan))
        .unwrap();
    harness
        .commands
        .send(Command::SubmitPrompt {
            text: "Add a logout button to the profile screen".into(),
        })
        .unwrap();
    let events = collect(&mut harness.subscription, Duration::from_secs(90)).await;

    assert!(
        sessions(&events)
            .iter()
            .all(|session| session.permission_mode == PermissionMode::Plan)
    );
    let text = "Add a logout button to the profile screen";
    let submitted = traces(&events)
        .iter()
        .filter(|trace| trace.kind == TraceKind::Prompt && trace.summary == text)
        .count();
    assert_eq!(submitted, 1);

    let queued_task = sessions(&events)
        .into_iter()
        .find(|session| session.title == text)
        .unwrap();
    assert_eq!(queued_task.prompt, text);
    assert_eq!(queued_task.stage, Stage::Planner);
}

#[tokio::test(start_paused = true)]
async fn player_stops_when_the_command_channel_closes() {
    let bus = EventBus::new(1024);
    let mut subscription = bus.subscribe();
    let (commands, receiver) = command_channel();
    let player = tokio::spawn(DemoPlayer::new(bus, receiver, "/tmp/harbor_app").run());
    collect(&mut subscription, Duration::from_secs(3)).await;

    drop(commands);
    tokio::time::timeout(Duration::from_secs(60), player)
        .await
        .unwrap()
        .unwrap();
    assert!(
        matches!(subscription.recv().await, BusRecv::Closed) || {
            let rest = collect(&mut subscription, Duration::from_secs(1)).await;
            rest.len() < 4
        }
    );
}
