#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use ade_board::{BoardState, Limit, RunIs, RunState};
use ade_ui::quit;
use gpui_kit::TestAppContext;
use support::{cockpit, open};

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
    let warning = cx.update(|_, cx| quit::blocker(&cockpit, cx)).unwrap();
    assert!(
        warning.contains("\u{201c}Sign in\u{201d} is still running"),
        "{warning}"
    );
    desk.update(cx, |desk, cx| desk.receive(state(RunIs::Passed), cx));
    assert_eq!(cx.update(|_, cx| quit::blocker(&cockpit, cx)), None);
}
