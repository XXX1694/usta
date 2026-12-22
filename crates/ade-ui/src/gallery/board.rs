use std::sync::Arc;

use ade_board::{
    BoardState, Difference, DifferenceIs, LaneIs, LaneState, RunIs, RunState, StepIs, StepState,
};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, Global, Pixels, Window, div, px};

use crate::board::{BoardPage, Place};
use crate::cockpit::Cockpit;
use crate::theme::layout;

const WIDTH: Pixels = px(900.);
const HEIGHT: Pixels = px(860.);

const LANES: [(&str, &str, &str); 3] = [
    ("iPhone 17 Pro", "ios", ""),
    (
        "Pixel 9 Pro, dark, large text",
        "android",
        "dark, large text",
    ),
    ("Web page", "web", ""),
];
const STEPS: [&str; 5] = [
    "Tap the button \"Sign in\"",
    "Check: The trips are open",
    "Check: One can settle up",
    "Tap the button \"New expense\"",
    "Check: The euro is found",
];

fn steps(is: [StepIs; 5]) -> Vec<StepState> {
    is.map(|is| StepState {
        is,
        took: matches!(is, StepIs::Passed | StepIs::Failed)
            .then_some(std::time::Duration::from_millis(1_400)),
        ..StepState::default()
    })
    .into()
}

fn run() -> RunState {
    use StepIs::{Ahead, Failed, NotReached, Now, Passed};
    let states = [
        (
            LaneIs::Playing { step: 3 },
            steps([Passed, Passed, Passed, Now, Ahead]),
        ),
        (
            LaneIs::Failed {
                step: Some(2),
                why: "looked for the button \"Settle up\"".to_owned(),
            },
            steps([Passed, Passed, Failed, NotReached, NotReached]),
        ),
        (LaneIs::Passed, steps([Passed; 5])),
    ];
    RunState {
        id: "gallery".to_owned(),
        scenario: "Add an expense".to_owned(),
        is: RunIs::Going,
        steps: STEPS.map(str::to_owned).into(),
        lanes: LANES
            .into_iter()
            .zip(states)
            .map(|((name, platform, variant), (state, steps))| LaneState {
                name: name.to_owned(),
                platform: platform.to_owned(),
                variant: variant.to_owned(),
                state,
                steps,
                ..LaneState::default()
            })
            .collect(),
        differences: vec![Difference {
            step: 1,
            lane: 2,
            is: DifferenceIs::Text,
            words: "Web page shows \"My trips\", the others \"Trips\".".to_owned(),
        }],
        ..RunState::default()
    }
}

struct Sample(Entity<BoardPage>);

impl Global for Sample {}

pub(super) fn set_up(window: &mut Window, cx: &mut App) {
    let cockpit = cx.new(|cx| Cockpit::new(None, None, cx));
    cockpit.update(cx, |cockpit, cx| {
        cockpit.set_window_width(layout::SIDEBAR_WIDTH + WIDTH, cx);
    });
    let page = cx.new(|cx| BoardPage::new(cockpit.clone(), window, cx));
    let desk = cockpit.read(cx).desk().clone();
    let run = run();
    desk.update(cx, |desk, cx| {
        desk.show(Place::Run(run.id.clone()), cx);
        let state = BoardState {
            runs: vec![Arc::new(run)],
            ..BoardState::default()
        };
        desk.receive(Arc::new(state), cx);
    });
    cx.set_global(Sample(page));
}

pub(super) fn board(cx: &App) -> AnyElement {
    let page = cx.try_global::<Sample>().map(|sample| sample.0.clone());
    div().w(WIDTH).h(HEIGHT).children(page).into_any_element()
}
