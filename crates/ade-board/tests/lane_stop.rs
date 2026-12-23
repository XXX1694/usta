#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use ade_board::{LaneIs, Limit, RunIs, Variant};
use ade_devices::Theme;
use support::{NINE, TWO, Traits, WEB, desk, desk_with};

fn slow() -> Traits {
    Traits {
        slow: Duration::from_millis(60),
        ..Traits::default()
    }
}

fn plays(state: &LaneIs) -> bool {
    matches!(state, LaneIs::Playing { .. })
}

#[test]
fn a_stopped_lane_leaves_the_others_alone_and_the_run_is_judged_by_them() {
    let desk = desk(&[(TWO, slow()), (NINE, Traits::default())]);
    let id = desk.board.start(desk.order(&[TWO, NINE], vec![])).unwrap();
    desk.until(&id, "first step", |run| plays(&run.lanes[0].state));
    assert!(desk.board.stop_lane(&id, 0));
    let run = desk.finished(&id);
    assert_eq!(run.lanes[0].state, LaneIs::Stopped);
    assert_eq!(run.lanes[1].state, LaneIs::Passed);
    assert_eq!(run.is, RunIs::Passed);
    assert_eq!(
        run.conclusion,
        "Sign in passed on 1 of 2 lanes, the rest was stopped."
    );
    assert_eq!(desk.lines(TWO).last().map(String::as_str), Some("leave"));
}

#[test]
fn a_stopped_variant_makes_room_for_the_next_one_on_the_same_phone() {
    let desk = desk(&[(TWO, slow())]);
    let dark = Variant {
        theme: Some(Theme::Dark),
        ..Variant::default()
    };
    let order = desk.order(&[TWO], vec![Variant::default(), dark]);
    let id = desk.board.start(order).unwrap();
    desk.until(&id, "first step", |run| plays(&run.lanes[0].state));
    assert!(desk.board.stop_lane(&id, 0));
    let run = desk.finished(&id);
    let states: Vec<&LaneIs> = run.lanes.iter().map(|lane| &lane.state).collect();
    assert_eq!(states, [&LaneIs::Stopped, &LaneIs::Passed]);
}

#[test]
fn a_waiting_lane_stops_at_once_and_stopping_them_all_stops_the_run() {
    let tight = Limit {
        gigabytes: 1.0,
        cores: 1.0,
    };
    let desk = desk_with(&[(TWO, slow()), (WEB, slow())], tight);
    let id = desk.board.start(desk.order(&[TWO, WEB], vec![])).unwrap();
    desk.until(&id, "queue", |run| {
        let waits = |state: &LaneIs| matches!(state, LaneIs::Waiting { .. });
        run.lanes.iter().any(|lane| waits(&lane.state))
            && run.lanes.iter().any(|lane| plays(&lane.state))
    });
    let waiting = desk
        .run(&id)
        .lanes
        .iter()
        .position(|lane| !plays(&lane.state));
    let waiting = waiting.unwrap();
    assert!(desk.board.stop_lane(&id, waiting));
    assert_eq!(desk.run(&id).lanes[waiting].state, LaneIs::Stopped);
    assert!(desk.board.stop_lane(&id, 1 - waiting));
    let run = desk.finished(&id);
    assert_eq!(run.is, RunIs::Stopped);
    assert!(!desk.board.stop_lane(&id, 0), "the run is over");
    assert!(!desk.board.stop_lane("nothing", 0));
}
