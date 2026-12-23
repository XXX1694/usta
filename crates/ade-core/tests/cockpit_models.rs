#![allow(clippy::unwrap_used, clippy::expect_used)]

use ade_core::{
    ActivityItem, ActivityState, AgentKind, AgentStatus, ContextUsage, DetailLevel, PlanUsage,
    Project, ProjectId, SessionId, SessionTask, Stage, Surface, TaskProgress, TaskSession,
    TaskState, TraceEvent, TraceKind,
};
use serde_json::json;

#[test]
fn project_round_trips_and_keeps_each_surface_once() {
    let project = Project::new("harbor_app", "/work/harbor_app")
        .with_stack("Flutter")
        .with_surfaces([Surface::IosSim, Surface::Android, Surface::IosSim])
        .with_max_slots(3);

    assert_eq!(project.surfaces, [Surface::IosSim, Surface::Android]);
    assert!(project.has_surface(Surface::Android));
    assert!(!project.has_surface(Surface::Runtime));

    let text = serde_json::to_string(&project).unwrap();
    assert_eq!(serde_json::from_str::<Project>(&text).unwrap(), project);
    assert_eq!(
        serde_json::to_value(Surface::IosSim).unwrap(),
        json!("ios_sim")
    );
}

#[test]
fn slot_count_stays_inside_the_supported_pool_size() {
    assert_eq!(Project::new("a", "/a").max_slots, 2);
    assert_eq!(Project::new("a", "/a").with_max_slots(0).max_slots, 1);
    assert_eq!(Project::new("a", "/a").with_max_slots(9).max_slots, 4);
}

#[test]
fn activity_item_reads_as_one_human_line_and_tracks_its_state() {
    let mut item = ActivityItem::new(SessionId::new(), "Implementer", "working on AuthBloc");
    assert_eq!(item.line(), "Implementer · working on AuthBloc");
    assert_eq!(item.state, ActivityState::Running);
    assert_eq!(item.duration(), None);

    item.set_state(ActivityState::NeedsYou);
    assert_eq!(item.finished_at, None);

    item.set_state(ActivityState::Done);
    let finished_at = item.finished_at.unwrap();
    assert!(item.duration().is_some());

    item.set_state(ActivityState::Done);
    assert_eq!(item.finished_at, Some(finished_at));

    item.set_state(ActivityState::Running);
    assert_eq!(item.finished_at, None);

    let text = serde_json::to_string(&item).unwrap();
    assert_eq!(serde_json::from_str::<ActivityItem>(&text).unwrap(), item);
    assert_eq!(
        serde_json::to_value(ActivityState::NeedsYou).unwrap(),
        json!("needs_you")
    );
}

#[test]
fn detail_levels_are_ordered_from_task_to_raw() {
    assert!(DetailLevel::Task < DetailLevel::Activity);
    assert!(DetailLevel::Activity < DetailLevel::Raw);
    assert_eq!(DetailLevel::default(), DetailLevel::Activity);
    assert_eq!(
        serde_json::to_value(DetailLevel::Raw).unwrap(),
        json!("raw")
    );
}

#[test]
fn every_trace_kind_has_a_default_detail_level() {
    let level = |kind| TraceEvent::new(SessionId::new(), Stage::Direct, "claude", kind, "x").level;
    assert_eq!(level(TraceKind::Prompt), DetailLevel::Task);
    assert_eq!(level(TraceKind::GateCheck), DetailLevel::Activity);
    assert_eq!(level(TraceKind::Permission), DetailLevel::Activity);
    assert_eq!(level(TraceKind::ToolCall), DetailLevel::Raw);
    assert_eq!(level(TraceKind::FileEdit), DetailLevel::Raw);
    assert_eq!(level(TraceKind::Command), DetailLevel::Raw);

    let item = ActivityItem::new(SessionId::new(), "Gate", "cargo test");
    let event = TraceEvent::new(
        item.session_id,
        Stage::Gate,
        "Gate",
        TraceKind::GateCheck,
        "x",
    )
    .with_activity(item.id)
    .with_level(DetailLevel::Raw);
    assert_eq!(event.activity_id, Some(item.id));
    assert_eq!(event.level, DetailLevel::Raw);
    let text = serde_json::to_string(&event).unwrap();
    assert_eq!(serde_json::from_str::<TraceEvent>(&text).unwrap(), event);
}

#[test]
fn session_carries_what_a_home_card_and_the_status_strip_show() {
    let project_id = ProjectId::new();
    let mut session = TaskSession::new("Sticky header", "Pin the header", "/work/atlas-web")
        .with_project(project_id)
        .with_agent(AgentKind::Codex)
        .with_model("codex")
        .with_tasks(vec![
            SessionTask::new("Virtualise rows"),
            SessionTask::new("Pin the header"),
            SessionTask::new("Persist widths"),
        ])
        .with_agent_status(AgentStatus::NeedsYou);
    session.tasks[0].state = TaskState::Done;
    session.tasks[1].state = TaskState::InProgress;
    session.activity = Some("Implementer · working on the sticky header".into());
    session.attention = Some("Allow Bash: npm install".into());
    session.context = Some(ContextUsage {
        used_tokens: 50_000,
        window_tokens: 200_000,
    });
    session.plan = Some(PlanUsage {
        five_hour_percent: Some(41),
        weekly_percent: Some(18),
        ..PlanUsage::default()
    });

    assert_eq!(session.task_progress(), TaskProgress { done: 1, total: 3 });
    assert_eq!(session.task_progress().percent(), 33);
    assert_eq!(session.context.unwrap().percent(), 25);
    assert!(session.is_active());

    let text = serde_json::to_string(&session).unwrap();
    assert_eq!(serde_json::from_str::<TaskSession>(&text).unwrap(), session);

    session.agent_status = AgentStatus::Done;
    assert!(!session.is_active());
}

#[test]
fn usage_percentages_are_safe_at_the_edges() {
    assert_eq!(TaskProgress::default().percent(), 0);
    assert_eq!(ContextUsage::default().percent(), 0);
    let over = ContextUsage {
        used_tokens: 300_000,
        window_tokens: 200_000,
    };
    assert_eq!(over.percent(), 100);
}

#[test]
fn records_written_before_the_cockpit_fields_still_decode() {
    let session = TaskSession::new("Old", "prompt", "/work/old");
    let mut value = serde_json::to_value(&session).unwrap();
    let fields = value.as_object_mut().unwrap();
    for field in [
        "project_id",
        "agent",
        "model",
        "activity",
        "attention",
        "tasks",
        "context",
        "plan",
        "trouble",
    ] {
        assert!(fields.remove(field).is_some(), "{field} is serialized");
    }
    assert_eq!(
        serde_json::from_value::<TaskSession>(value).unwrap(),
        session
    );

    let event = TraceEvent::new(
        session.id,
        Stage::Gate,
        "Gate",
        TraceKind::GateCheck,
        "check",
    );
    let mut value = serde_json::to_value(&event).unwrap();
    let fields = value.as_object_mut().unwrap();
    assert!(fields.remove("level").is_some());
    assert!(fields.remove("activity_id").is_some());
    assert_eq!(serde_json::from_value::<TraceEvent>(value).unwrap(), event);
}

#[test]
fn status_labels_match_the_cockpit_wording() {
    assert_eq!(AgentStatus::NeedsYou.label(), "Needs you");
    assert_eq!(AgentStatus::GateFailed.label(), "Gate failed");
    assert_eq!(AgentStatus::ReadyForReview.label(), "Ready for review");
    assert_eq!(AgentKind::Claude.label(), "claude");
    assert_eq!(Surface::IosSim.label(), "iOS Sim");
    assert_eq!(DetailLevel::Task.label(), "Tasks");
}
