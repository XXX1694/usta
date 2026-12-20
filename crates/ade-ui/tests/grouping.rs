#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, Project, TaskSession, ToolStatus, TraceKind, TracePayload};
use ade_ui::cockpit::{CockpitState, GroupKey, HomeKey, home_sections};
use ade_ui::ids;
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

#[gpui_kit::test]
fn home_draws_its_sections_in_attention_order(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let quiet = project("ledger-api");
    let mut events = vec![
        BusEvent::Project(Arc::new(harbor.clone())),
        BusEvent::Project(Arc::new(quiet)),
    ];
    events.extend(
        every_status(&harbor)
            .into_iter()
            .map(|session| BusEvent::Session(Arc::new(session))),
    );
    feed(&shell, cx, events);

    assert!(in_order(
        cx,
        vec![
            ids::home_section(HomeKey::NeedsYou),
            ids::home_section(HomeKey::Working),
            ids::home_section(HomeKey::Review),
            ids::home_section(HomeKey::Idle),
            ids::HOME_PROJECTS.into(),
        ]
    ));
}

#[gpui_kit::test]
fn the_sidebar_draws_pinned_then_working_then_projects(cx: &mut TestAppContext) {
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
    support::frame(cx);

    assert!(in_order(
        cx,
        vec![
            ids::sidebar_group(GroupKey::Pinned),
            ids::sidebar_group(GroupKey::Working),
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
