use std::sync::Arc;

use crate::support::{self, feed, open, open_session, project, session, trace};
use ade_core::{
    AgentStatus, BusEvent, Cause, GateStatus, Limit, PlanUsage, Project, SessionId, TaskSession,
    ToolStatus, TraceKind, TracePayload, Trouble, time,
};
use ade_ui::cockpit::{CockpitState, GroupKey, HomeKey, is_moving, sidebar_groups};
use ade_ui::ids;
use chrono::TimeDelta;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Bounds, ElementId, Pixels, TestAppContext, VisualTestContext};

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
fn a_session_goes_up_when_it_asks_and_the_others_keep_their_order() {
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
    let above = |state: &CockpitState| -> Vec<(GroupKey, Vec<SessionId>)> {
        let groups = sidebar_groups(state, &[]).into_iter();
        let moving = groups.filter(|group| !matches!(group.key, GroupKey::Project(_)));
        let ids = moving.map(|group| {
            let sessions = group.sessions.iter().map(|session| session.id);
            (group.key, sessions.collect())
        });
        ids.collect()
    };
    let order = vec![unlock.id, picker.id, header.id];
    assert_eq!(above(&state), [(GroupKey::Working, order)]);

    for status in [AgentStatus::NeedsYou, AgentStatus::GateFailed] {
        let mut moved = picker.clone();
        moved.agent_status = status;
        moved.updated_at += TimeDelta::minutes(5);
        state.apply(&BusEvent::Session(Arc::new(moved)), &mut changes);
        assert_eq!(
            above(&state),
            [
                (GroupKey::NeedsYou, vec![picker.id]),
                (GroupKey::Working, vec![unlock.id, header.id]),
            ]
        );
    }
}

#[test]
fn a_session_at_its_limit_rests_in_its_project_until_the_limit_is_over() {
    let harbor = project("harbor_app");
    let mut limited = session(&harbor, "Image cache", AgentStatus::NeedsYou);
    let limit = Trouble::new(Cause::Limit(Limit::FiveHour));
    let at = |minutes| Some(time::now() + TimeDelta::minutes(minutes));
    limited.trouble = Some(limit.resetting(at(40)));
    let key = |session: &TaskSession| {
        let state = state_of(&harbor, std::slice::from_ref(session));
        sidebar_groups(&state, &[])[0].key
    };
    assert_eq!(key(&limited), GroupKey::Project(harbor.id));
    assert_eq!(HomeKey::of(&limited), HomeKey::Idle);
    limited.trouble = limited.trouble.map(|limit| limit.resetting(at(-1)));
    assert_eq!(key(&limited), GroupKey::NeedsYou);
}

#[test]
fn who_asks_stands_above_what_was_cut_off_when_usta_closed() {
    let harbor = project("harbor_app");
    let mut cut = session(&harbor, "Map tiles", AgentStatus::Failed);
    cut.trouble = Some(Trouble::new(Cause::Cut).cutting_short(true));
    let asking = session(&harbor, "Sticky header", AgentStatus::NeedsYou);
    let state = state_of(&harbor, &[cut.clone(), asking.clone()]);
    let first = sidebar_groups(&state, &[]).remove(0);
    let ids: Vec<SessionId> = first.sessions.iter().map(|session| session.id).collect();
    assert_eq!(
        (first.key, ids),
        (GroupKey::NeedsYou, vec![asking.id, cut.id])
    );
    assert_eq!(state.needs_you_count(), 2);
}

#[test]
fn a_folded_group_of_before_is_read_as_the_working_one() {
    assert_eq!(GroupKey::named("active"), Some(GroupKey::Working));
    for key in [GroupKey::Pinned, GroupKey::NeedsYou, GroupKey::Working] {
        assert_eq!(GroupKey::named(&key.name()), Some(key));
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
    let places: Vec<Bounds<Pixels>> = order
        .into_iter()
        .map(|id| cx.update(|window, _| window.find(id).bounds()))
        .collect();
    let lanes = [0, 0, 1, 2, 2, 2];
    for at in 1..places.len() {
        let (before, here) = (places[at - 1], places[at]);
        match lanes[at - 1] == lanes[at] {
            true => assert!(before.top() < here.top(), "{at}: under it in its lane"),
            false => assert!(before.right() <= here.left(), "{at}: in the next lane"),
        }
    }
}

#[gpui_kit::test]
fn the_strip_draws_the_pinned_pill_first_and_the_projects_come_in_their_order(
    cx: &mut TestAppContext,
) {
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
            BusEvent::Session(Arc::new(busy.clone())),
            BusEvent::Session(Arc::new(asking.clone())),
        ],
    );
    open_session(&shell, cx, asking.id);
    cx.update(|window, cx| window.click(ids::SESSION_PIN, cx));
    support::wakeups::pass(30, cx);
    let left = |cx: &mut VisualTestContext, id: ElementId| {
        cx.update(|window, _| window.find(id).bounds().left())
    };
    assert!(
        left(cx, ids::pill(asking.id)) < left(cx, ids::pill(busy.id)),
        "the pinned one stands first in the strip"
    );
    crate::support::kept::call_the_projects(&shell, cx);
    support::wakeups::pass(30, cx);
    assert!(in_order(
        cx,
        vec![
            ids::SIDEBAR_PROJECTS.into(),
            ids::sidebar_group(GroupKey::Project(harbor.id)),
            ids::sidebar_session(busy.id),
            ids::sidebar_group(GroupKey::Project(atlas.id)),
            ids::sidebar_session(asking.id),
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

    let mut on_home = state.on_home();
    on_home.retain(|session| HomeKey::of(session) == HomeKey::NeedsYou);
    assert_eq!(ids(on_home), failing);
    assert_eq!(state.needs_you_count(), 2);
    assert_eq!(ids(state.pending()), failing);
    let mut groups = sidebar_groups(&state, &[]).into_iter();
    let mut next = || groups.next().map(|group| (group.key, ids(group.sessions)));
    assert_eq!(next(), Some((GroupKey::NeedsYou, failing.to_vec())));
    assert_eq!(next(), Some((GroupKey::Working, vec![sessions[2].id])));
}

#[test]
fn an_ended_session_is_never_drawn_as_an_active_one() {
    let harbor = project("harbor_app");
    for status in [AgentStatus::Done, AgentStatus::Failed] {
        let ended = session(&harbor, "Old task", status).with_gate_status(GateStatus::Failed);
        assert!(!is_moving(&ended), "{status:?}");
        let groups_of = state_of(&harbor, &[ended]);
        let groups = sidebar_groups(&groups_of, &[]);
        let is_of_a_project = |key| matches!(key, GroupKey::Project(_));
        assert!(groups.iter().all(|group| is_of_a_project(group.key)));
    }
}
