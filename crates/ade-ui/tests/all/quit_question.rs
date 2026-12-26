use std::sync::Arc;

use crate::leaving::with_a_store_that_refuses;
use crate::support::{cockpit, feed, frame, open, project, session, wait_until};
use ade_board::{BoardState, Limit, RunIs, RunState};
use ade_core::{
    AgentStatus, BusEvent, Guest, QueueDraft, QueueRules, QueueStep, QueuedTask, Store,
    TaskSession, time,
};
use ade_ui::quit;
use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, TestAppContext};

#[gpui_kit::test]
fn quitting_asks_first_while_a_scenario_plays(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let cockpit = cockpit(&shell, cx);
    let desk = cx.update(|_, cx| cockpit.read(cx).desk().clone());
    let state = |is: RunIs| {
        let run = RunState {
            id: "1".to_owned(),
            scenario: "Sign in".to_owned(),
            is,
            ..RunState::default()
        };
        Arc::new(BoardState {
            limit: Limit::of_this_mac(),
            runs: vec![Arc::new(run)],
        })
    };
    desk.update(cx, |desk, cx| desk.receive(state(RunIs::Going), cx));
    let asks = |cx: &mut App| quit::parting_of(&cockpit, quit::Why::Asked, cx);
    let warning = cx.update(|_, cx| asks(cx)).unwrap().note;
    assert!(
        warning.contains("\u{201c}Sign in\u{201d} is still running"),
        "{warning}"
    );
    desk.update(cx, |desk, cx| desk.receive(state(RunIs::Passed), cx));
    assert_eq!(cx.update(|_, cx| asks(cx)), None);
}

#[gpui_kit::test]
fn quitting_names_the_lines_a_store_in_trouble_has_not_taken(cx: &mut TestAppContext) {
    let scene = with_a_store_that_refuses();
    let (shell, cx) = open(cx, None);
    let cockpit = cockpit(&shell, cx);
    cx.update(|_, cx| quit::save_first(Arc::clone(&scene.stored), cx));
    wait_until(cx, "the trouble to be known", |_| {
        scene.stored.recorder.unsaved() == 1
    });
    assert_eq!(
        cx.update(|_, cx| quit::parting_of(&cockpit, quit::Why::Asked, cx))
            .map(|parting| parting.note)
            .as_deref(),
        Some("One line of your chats is not saved yet and may be lost.")
    );
    scene.runtime.shutdown_background();
}

#[gpui_kit::test]
fn an_agent_without_a_terminal_is_no_terminal_that_still_runs(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.update(|_, cx| quit::plays_a_host(cx));
    let cockpit = cockpit(&shell, cx);
    let store = Arc::new(Store::open_in_memory().unwrap());
    cockpit.update(cx, |cockpit, cx| cockpit.use_store(store, cx));
    let harbor = project("harbor_app");
    let guest = session(&harbor, "Round the total", AgentStatus::Idle)
        .with_guest(Guest::named("gemini", "Gemini CLI"));
    for (status, asks) in [
        (AgentStatus::Idle, false),
        (AgentStatus::ReadyForReview, false),
        (AgentStatus::Working, true),
        (AgentStatus::NeedsYou, true),
    ] {
        let mut known = TaskSession::clone(&guest);
        known.agent_status = status;
        known.touch();
        feed(&shell, cx, vec![BusEvent::Session(Arc::new(known))]);
        cx.update(|window, cx| quit::request(&cockpit, window, cx));
        frame(cx);
        let is_asked = cx.update(|window, cx| window.has_active_dialog(cx));
        assert_eq!(is_asked, asks, "{status:?}");
        cx.update(|window, cx| window.close_all_dialogs(cx));
        frame(cx);
    }
}

#[gpui_kit::test]
fn a_task_that_waits_for_the_limit_is_not_stopped_without_a_word(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.update(|_, cx| quit::plays_a_host(cx));
    let cockpit = cockpit(&shell, cx);
    let store = Arc::new(Store::open_in_memory().unwrap());
    cockpit.update(cx, |cockpit, cx| cockpit.use_store(store, cx));
    let draft = QueueDraft::new(project("harbor_app").id, "Cover the exporter");
    let mut task = QueuedTask::new(draft, 1, time::now());
    let at_rest = QueueRules::default();
    let paused = QueueRules {
        paused: true,
        ..QueueRules::default()
    };
    for (step, rules, asks) in [
        (QueueStep::Limited, &at_rest, true),
        (QueueStep::Waiting, &at_rest, true),
        (QueueStep::Limited, &paused, false),
        (QueueStep::Done, &at_rest, false),
    ] {
        task.step = step;
        let told = vec![
            BusEvent::QueueState(Arc::new(rules.clone())),
            BusEvent::QueueTask(Arc::new(task.clone())),
        ];
        feed(&shell, cx, told);
        cx.update(|window, cx| quit::request(&cockpit, window, cx));
        frame(cx);
        let is_asked = cx.update(|window, cx| window.has_active_dialog(cx));
        assert_eq!(is_asked, asks, "{step:?}, paused: {}", rules.paused);
        cx.update(|window, cx| window.close_all_dialogs(cx));
        frame(cx);
    }
}
