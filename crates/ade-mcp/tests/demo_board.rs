#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_board::{LaneIs, Order, RunIs, RunState, StepIs, Variant, playback};
use ade_core::EventBus;
use ade_devices::{Beats, TextSize, Theme};
use ade_mcp::{BoardView, DemoMachine, Toolbox};

const PASSWORD: &str = "lighthouse-26";

fn finished(board: &BoardView, id: &str) -> Arc<RunState> {
    let gives_up = Instant::now() + Duration::from_secs(30);
    let state = board.state();
    loop {
        let run = Arc::clone(state.borrow().run(id).unwrap());
        if run.is != RunIs::Going {
            return run;
        }
        assert!(Instant::now() < gives_up, "it never ends: {run:#?}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn the_company_of_the_demo_plays_one_scenario_and_one_lane_fails() {
    let home = tempfile::tempdir().unwrap();
    let machine = Arc::new(DemoMachine::with_company(Beats::default()));
    let toolbox = Toolbox::on(EventBus::new(16), home.path(), machine);
    let board = toolbox.board();
    let devices: Vec<String> = board.devices().into_iter().map(|it| it.id).collect();
    assert_eq!(devices.len(), 3);
    let kept = DemoMachine::saved();
    assert!(kept.iter().all(|kept| kept.scenario.is_ok()), "{kept:#?}");
    let scenario = kept[0].scenario.clone().unwrap();
    let large = Variant {
        theme: Some(Theme::Dark),
        text_size: Some(TextSize::Large),
        ..Variant::default()
    };
    let id = board
        .start(Order {
            scenario,
            owner: String::new(),
            devices,
            variants: vec![Variant::default(), large],
            values: BTreeMap::from([("password".to_owned(), PASSWORD.to_owned())]),
        })
        .unwrap();
    let run = finished(&board, &id);
    let failed: Vec<&str> = run
        .lanes
        .iter()
        .filter(|lane| matches!(lane.state, LaneIs::Failed { .. }))
        .map(|lane| lane.name.as_str())
        .collect();
    assert_eq!(failed, ["Pixel 9 Pro, dark, large text"], "{run:#?}");
    assert_eq!(run.lanes.len(), 6);
    let lane = run.lanes.iter().find(|lane| lane.still.is_some()).unwrap();
    assert_eq!(lane.steps[4].is, StepIs::Failed);
    let film = playback(lane.film.as_deref().unwrap()).unwrap();
    let last = &film.last().unwrap().bgra;
    let light = last.iter().map(|byte| u64::from(*byte)).sum::<u64>() / last.len() as u64;
    assert!(
        light < 128,
        "it ends in the dark, before the theme went back"
    );
    let earlier = board.earlier();
    assert_eq!(earlier.len(), 1);
    let read = earlier[0].run.as_ref().unwrap();
    assert_eq!(read.conclusion, run.conclusion);
    let written =
        std::fs::read_to_string(home.path().join("reports").join(&id).join("report.json"));
    assert!(!written.unwrap().contains(PASSWORD));
}
