#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, GateStatus, PlanUsage, Project, SessionId, TaskSession, ToolStatus,
    TraceKind, TracePayload,
};
use ade_ui::cockpit::{CockpitState, GroupKey, HomeKey, home_sections, is_moving, sidebar_groups};
use ade_ui::ids;
use chrono::TimeDelta;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Pixels, TestAppContext, VisualTestContext};
use support::{feed, open, open_session, project, session, trace};

fn top(cx: &mut VisualTestContext, id: ElementId) -> Pixels {
    cx.update(|window, _| window.find(id).bounds().origin.y)
}

fn in_order(cx: &mut VisualTestContext, ids: Vec<ElementId>) -> bool {
    let tops: Vec<Pixels> = ids.into_iter().map(|id| top(cx, id)).collect();
    tops.windows(2).all(|pair| pair[0] < pair[1])
}

fn every_status(harbor: &Project) -> Vec<TaskSession> {
    [
        ("Idle tidy-up", AgentStatus::Idle),
        ("Ready unlock", AgentStatus::ReadyForReview),
        ("Busy picker", AgentStatus::Working),
        ("Failed checks", AgentStatus::GateFailed),
        ("Asking header", AgentStatus::NeedsYou),
    ]
    .into_iter()
    .map(|(title, status)| session(harbor, title, status))
    .collect()
}

fn state_of(harbor: &Project, sessions: &[TaskSession]) -> CockpitState {
    let mut state = CockpitState::default();
    let mut changes = Vec::new();
    state.apply(&BusEvent::Project(Arc::new(harbor.clone())), &mut changes);
    for session in sessions {
        state.apply(&BusEvent::Session(Arc::new(session.clone())), &mut changes);
    }
    state
}

#[test]
fn home_puts_what_needs_you_first() {
    let harbor = project("harbor_app");
    let sessions = every_status(&harbor);
    let state = state_of(&harbor, &sessions);

    let layout: Vec<(HomeKey, Vec<String>)> = home_sections(&state, false)
        .into_iter()
        .map(|section| {
            let titles = section
                .sessions
                .iter()
                .map(|session| session.title.clone())
                .collect();
            (section.key, titles)
        })
        .collect();
    assert_eq!(
        layout,
        [
            (
                HomeKey::NeedsYou,
                vec!["Failed checks".to_owned(), "Asking header".to_owned()]
            ),
            (HomeKey::Working, vec!["Busy picker".to_owned()]),
            (HomeKey::Review, vec!["Ready unlock".to_owned()]),
            (HomeKey::Idle, vec!["Idle tidy-up".to_owned()]),
        ]
    );

    let pending: Vec<HomeKey> = home_sections(&state, true)
        .into_iter()
        .map(|section| section.key)
        .collect();
    assert_eq!(pending, [HomeKey::NeedsYou, HomeKey::Review]);
}

#[test]
fn a_session_keeps_its_place_when_it_asks_or_fails_its_checks() {
    let (harbor, atlas) = (project("harbor_app"), project("atlas-web"));
    let header = session(&atlas, "Sticky header", AgentStatus::Working);
    let unlock = session(&harbor, "Biometric unlock", AgentStatus::Working);
    let picker = session(&harbor, "Currency picker", AgentStatus::Working);
    let mut state = state_of(&harbor, &[]);
    let mut changes = Vec::new();
    state.apply(&BusEvent::Project(Arc::new(atlas)), &mut changes);
    for session in [&header, &unlock, &picker] {
        state.apply(&BusEvent::Session(Arc::new(session.clone())), &mut changes);
    }
    let order = [unlock.id, picker.id, header.id];
    let active = |state: &CockpitState| -> Vec<SessionId> {
        let groups = sidebar_groups(state, &[], "");
        assert_eq!(groups[0].key, GroupKey::Active);
        groups[0]
            .sessions
            .iter()
            .map(|session| session.id)
            .collect()
    };
    assert_eq!(active(&state), order);

    for status in [AgentStatus::NeedsYou, AgentStatus::GateFailed] {
        let mut moved = unlock.clone();
        moved.agent_status = status;
        moved.updated_at += TimeDelta::minutes(5);
        state.apply(&BusEvent::Session(Arc::new(moved)), &mut changes);
        assert_eq!(active(&state), order);
    }
}

#[test]
fn plan_usage_comes_from_the_session_heard_last() {
    let harbor = project("harbor_app");
    let told = |minutes: i64, percent: u8| {
        let mut told = session(&harbor, "Biometric unlock", AgentStatus::Working);
        told.updated_at += TimeDelta::minutes(minutes);
        told.plan = Some(PlanUsage {
            five_hour_percent: Some(percent),
            weekly_percent: Some(18),
            ..PlanUsage::default()
        });
        told
    };
    assert_eq!(state_of(&harbor, &[]).plan(), None);
    let state = state_of(&harbor, &[told(9, 41), told(2, 12)]);
    assert_eq!(
        state.plan().and_then(|plan| plan.five_hour_percent),
        Some(41)
    );
}

#[gpui_kit::test]
fn home_draws_its_sessions_in_attention_order(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let quiet = project("ledger-api");
    let [idle, ready, busy, failed, asking] = every_status(&harbor).try_into().unwrap();
    let mut events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Project(Arc::new(quiet)),
    ];
    let sessions = [&idle, &ready, &busy, &failed, &asking];
    events.extend(sessions.map(|session| BusEvent::Session(Arc::new(session.clone()))));
    feed(&shell, cx, events);

    let rows = [&failed, &asking, &busy, &ready, &idle];
    let mut order: Vec<ElementId> = rows
        .iter()
        .map(|session| ids::session_menu("home", session.id))
        .collect();
    order.push(ids::HOME_PROJECTS.into());
    assert!(in_order(cx, order));
}

#[gpui_kit::test]
fn the_sidebar_draws_pinned_then_active_then_projects(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let atlas = project("atlas-web");
    let busy = session(&harbor, "Busy picker", AgentStatus::Working);
    let asking = session(&atlas, "Asking header", AgentStatus::NeedsYou);
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(harbor.clone())),
            BusEvent::Project(Arc::new(atlas.clone())),
            BusEvent::Session(Arc::new(busy)),
            BusEvent::Session(Arc::new(asking.clone())),
        ],
    );
    open_session(&shell, cx, asking.id);
    cx.update(|window, cx| window.click(ids::SESSION_PIN, cx));
    support::wakeups::pass(30, cx);

    assert!(in_order(
        cx,
        vec![
            ids::sidebar_group(GroupKey::Pinned),
            ids::sidebar_group(GroupKey::Active),
            ids::sidebar_group(GroupKey::Project(harbor.id)),
            ids::sidebar_group(GroupKey::Project(atlas.id)),
        ]
    ));
}

#[gpui_kit::test]
fn reads_in_one_turn_merge_and_a_new_turn_starts_fresh(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let busy = session(&harbor, "Busy picker", AgentStatus::Working);
    let read = |path: &str| {
        trace(&busy, TraceKind::ToolCall, "Read")
            .with_payload(TracePayload::Tool {
                tool: "Read".to_owned(),
                input: serde_json::json!({ "file_path": path }),
                output: None,
                status: ToolStatus::Completed,
            })
            .finished()
    };
    let mut events = vec![
        BusEvent::Project(Arc::new(harbor.clone())),
        BusEvent::Session(Arc::new(busy.clone())),
        BusEvent::Trace(Arc::new(
            trace(&busy, TraceKind::Prompt, "Remember the currency").finished(),
        )),
    ];
    events.extend(
        ["lib/trip.dart", "lib/picker.dart", "lib/prefs.dart"]
            .into_iter()
            .map(|path| BusEvent::Trace(Arc::new(read(path)))),
    );
    events.push(BusEvent::Trace(Arc::new(
        trace(&busy, TraceKind::Prompt, "Now the tests").finished(),
    )));
    events.push(BusEvent::Trace(Arc::new(read("test/picker_test.dart"))));
    feed(&shell, cx, events);
    open_session(&shell, cx, busy.id);

    shell.read_with(cx, |shell, cx| {
        assert_eq!(
            shell.session().read(cx).row_count(),
            4,
            "prompt, three reads as one row, prompt, one read"
        );
    });
}

#[test]
fn failed_checks_are_told_the_same_way_everywhere() {
    let harbor = project("harbor_app");
    let checked =
        |title: &str, status| session(&harbor, title, status).with_gate_status(GateStatus::Failed);
    let sessions = [
        checked("Resting", AgentStatus::Idle),
        checked("To review", AgentStatus::ReadyForReview),
        checked("Fixing", AgentStatus::Working),
        session(&harbor, "Quiet", AgentStatus::Idle),
    ];
    let state = state_of(&harbor, &sessions);
    let failing = [sessions[0].id, sessions[1].id];
    let ids = |sessions: Vec<&Arc<TaskSession>>| -> Vec<SessionId> {
        sessions.into_iter().map(|session| session.id).collect()
    };

    let home = home_sections(&state, true).remove(0);
    assert_eq!(
        (home.key, ids(home.sessions)),
        (HomeKey::NeedsYou, failing.to_vec())
    );
    assert_eq!(state.needs_you_count(), 2);
    assert_eq!(ids(state.pending()), failing);
    let active = sidebar_groups(&state, &[], "").remove(0);
    assert_eq!(active.key, GroupKey::Active);
    assert_eq!(
        ids(active.sessions),
        [failing[0], failing[1], sessions[2].id]
    );
}

#[test]
fn an_ended_session_is_never_drawn_as_an_active_one() {
    let harbor = project("harbor_app");
    for status in [AgentStatus::Done, AgentStatus::Failed] {
        let ended = session(&harbor, "Old task", status).with_gate_status(GateStatus::Failed);
        assert!(!is_moving(&ended), "{status:?}");
        let groups_of = state_of(&harbor, &[ended]);
        let groups = sidebar_groups(&groups_of, &[], "");
        assert!(groups.iter().all(|group| group.key != GroupKey::Active));
    }
}
