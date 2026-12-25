use std::sync::Arc;
use std::time::Duration;

use ade_board::{
    BoardState, Difference, DifferenceIs, LaneIs, LaneState, Limit, RunIs, RunState, StepIs,
    StepState,
};
use ade_core::{EventBus, SessionId};
use ade_devices::Beats;
use ade_mcp::{DemoMachine, Toolbox};
use ade_ui::Shell;
use ade_ui::board::{Desk, Place};
use gpui_kit::base::test_support::{snapshots, texts};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, VisualTestContext, px, size};

use super::{cockpit, frame};

pub const RUN: &str = "20261222-1647-buy-a-ticket-340a1e";
pub const STEPS: [&str; 4] = [
    "Tap the button \"Add a ticket\"",
    "Check: The ticket is counted",
    "Check: One can pay",
    "Tap the button \"Pay\"",
];
pub const LIMIT: Limit = Limit {
    gigabytes: 48.0,
    cores: 14.0,
};
pub const WHY: &str = "the button \"Pay\" should be enabled and is disabled";

pub fn steps(done: usize, then: StepIs) -> Vec<StepState> {
    (0..STEPS.len())
        .map(|at| StepState {
            is: match at.cmp(&done) {
                std::cmp::Ordering::Less => StepIs::Passed,
                std::cmp::Ordering::Equal => then,
                std::cmp::Ordering::Greater if then == StepIs::Failed => StepIs::NotReached,
                std::cmp::Ordering::Greater => StepIs::Ahead,
            },
            took: (at < done).then_some(Duration::from_millis(1_400)),
            ..StepState::default()
        })
        .collect()
}

pub fn lane(name: &str, platform: &str, state: LaneIs, steps: Vec<StepState>) -> LaneState {
    let variant = name.split_once(", ").map_or("", |(_, variant)| variant);
    LaneState {
        name: name.to_owned(),
        device: format!("{platform}:{name}"),
        platform: platform.to_owned(),
        variant: variant.to_owned(),
        state,
        steps,
        ..LaneState::default()
    }
}

pub fn passed(name: &str, platform: &str) -> LaneState {
    lane(name, platform, LaneIs::Passed, steps(4, StepIs::Passed))
}

pub fn failed(name: &str, platform: &str) -> LaneState {
    let state = LaneIs::Failed {
        step: Some(2),
        why: WHY.to_owned(),
    };
    lane(name, platform, state, steps(2, StepIs::Failed))
}

pub fn waits(name: &str, platform: &str, why: &str) -> LaneState {
    let state = LaneIs::Waiting {
        why: why.to_owned(),
    };
    lane(name, platform, state, steps(0, StepIs::Ahead))
}

pub fn going(owner: Option<SessionId>) -> RunState {
    RunState {
        id: RUN.to_owned(),
        owner: owner.map(|id| id.to_string()).unwrap_or_default(),
        scenario: "Buy a ticket".to_owned(),
        begun: "2026-12-22 16:47".to_owned(),
        is: RunIs::Going,
        steps: STEPS.map(str::to_owned).into(),
        lanes: vec![
            passed("Web page", "web"),
            failed("Pixel 9 Pro, dark", "android"),
            lane(
                "iPhone 17 Pro",
                "ios",
                LaneIs::Playing { step: 2 },
                steps(2, StepIs::Now),
            ),
            waits(
                "iPhone 17 Pro, dark",
                "ios",
                "Waits: its device runs another lane.",
            ),
        ],
        differences: vec![Difference {
            step: 2,
            lane: 1,
            is: DifferenceIs::Result,
            words: "Only Pixel 9 Pro, dark failed here.".to_owned(),
        }],
        ..RunState::default()
    }
}

pub fn over(owner: Option<SessionId>) -> RunState {
    let mut run = going(owner);
    run.is = RunIs::Failed;
    run.took = Some(Duration::from_secs(66));
    run.lanes[2] = passed("iPhone 17 Pro", "ios");
    run.lanes[3] = passed("iPhone 17 Pro, dark", "ios");
    run.conclusion = format!(
        "Buy a ticket passed on 3 of 4 lanes. Pixel 9 Pro, dark failed at step 3 (Check: One can \
         pay): {WHY}."
    );
    run.report = Some("/tmp/usta/reports/report.html".into());
    run.differences.push(Difference {
        step: 1,
        lane: 0,
        is: DifferenceIs::Text,
        words: "Web page shows \"1 ticket\", the others \"One ticket\".".to_owned(),
    });
    run
}

pub fn desk(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Entity<Desk> {
    cockpit(shell, cx).read_with(cx, |cockpit, _| cockpit.desk().clone())
}

pub fn tell(shell: &Entity<Shell>, runs: Vec<RunState>, cx: &mut VisualTestContext) {
    let state = BoardState {
        limit: LIMIT,
        runs: runs.into_iter().map(Arc::new).collect(),
    };
    desk(shell, cx).update(cx, |desk, cx| desk.receive(Arc::new(state), cx));
    frame(cx);
}

pub fn show(shell: &Entity<Shell>, run: RunState, cx: &mut VisualTestContext) {
    cx.simulate_resize(size(px(1440.), px(900.)));
    let id = run.id.clone();
    tell(shell, vec![run], cx);
    cockpit(shell, cx).update(cx, |cockpit, cx| {
        cockpit.open_board_at(Place::Run(id), cx);
    });
    frame(cx);
}

pub fn says(cx: &mut VisualTestContext, words: &str) -> bool {
    cx.update(|window, _| {
        let named = snapshots(window)
            .iter()
            .any(|found| found.label().is_some_and(|label| label.contains(words)));
        named || texts(window).iter().any(|text| text.text().contains(words))
    })
}

pub fn label(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> Option<String> {
    let id = id.into();
    cx.update(|window, _| {
        let found = window.try_find(id)?;
        found.label().map(str::to_owned)
    })
}

pub fn sees(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> bool {
    let id = id.into();
    cx.update(|window, _| window.try_find(id).is_some())
}

pub fn click(cx: &mut VisualTestContext, id: impl Into<ElementId>) {
    let id = id.into();
    cx.update(|window, cx| window.click(id, cx));
    frame(cx);
}

pub fn company(home: &std::path::Path, beats: Beats) -> Toolbox {
    let beats = beats
        .with_acts_of(Duration::from_millis(30))
        .with_looks_of(Duration::from_millis(15));
    let machine = Arc::new(DemoMachine::with_company(beats));
    Toolbox::on(EventBus::new(64), home, machine)
}
