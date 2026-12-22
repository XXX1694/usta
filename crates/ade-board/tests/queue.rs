#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use ade_board::{LaneIs, Limit, Platform, RunIs, Variant};
use ade_devices::Theme;
use support::{NINE, TWO, Traits, WEB, desk, desk_with, sign_in};

fn slow() -> Traits {
    Traits {
        slow: Duration::from_millis(15),
        ..Traits::default()
    }
}

#[test]
fn what_does_not_fit_waits_in_a_queue_that_is_shown() {
    let small = Limit {
        gigabytes: 16.0,
        cores: 8.0,
    };
    let desk = desk_with(&[(NINE, slow()), (TWO, slow()), (WEB, slow())], small);
    assert!(desk.state().limit == small);
    let id = desk
        .board
        .start(desk.order(&[NINE, TWO, WEB], vec![]))
        .unwrap();
    let run = desk.until(&id, "queue", |run| {
        let waits = |at: usize| matches!(run.lanes[at].state, LaneIs::Waiting { .. });
        waits(1) && waits(2) && matches!(run.lanes[0].state, LaneIs::Playing { .. })
    });
    let why = |at: usize| match &run.lanes[at].state {
        LaneIs::Waiting { why } => why.clone(),
        other => format!("{other:?}"),
    };
    assert_eq!(why(1), "Waits for a place: 1 device runs.");
    assert_eq!(
        why(2),
        "Waits for a place: 1 device runs, one lane is ahead."
    );
    let text = desk.board.result(Some(&id), "").unwrap();
    assert!(
        text.starts_with("Sign in is running, 0 of 3 lanes are over."),
        "{text}"
    );
    assert!(text.contains("- Two: waits for a place"), "{text}");
    assert_eq!(desk.finished(&id).is, RunIs::Passed);
}

#[test]
fn a_run_that_is_stopped_leaves_the_queue_and_the_next_one_goes_on() {
    let desk = desk(&[(TWO, slow())]);
    let dark = Variant {
        theme: Some(Theme::Dark),
        ..Variant::default()
    };
    let first = desk.board.start(desk.order(&[TWO], vec![])).unwrap();
    let second = desk.board.start(desk.order(&[TWO], vec![dark])).unwrap();
    let third = desk.board.start(desk.order(&[TWO], vec![])).unwrap();
    let waits = desk.until(&second, "wait", |run| {
        matches!(run.lanes[0].state, LaneIs::Waiting { .. })
    });
    let LaneIs::Waiting { why } = &waits.lanes[0].state else {
        panic!("not waiting");
    };
    assert_eq!(why, "Waits: Two runs another lane.");
    desk.board.stop(&second);
    assert_eq!(desk.finished(&second).is, RunIs::Stopped);
    assert_eq!(desk.finished(&first).is, RunIs::Passed);
    assert_eq!(desk.finished(&third).is, RunIs::Passed);
    assert!(desk.lines(TWO).iter().all(|line| !line.starts_with("set")));
    assert!(
        !desk.board.stop(&second),
        "a run that is over cannot be stopped"
    );
}

#[test]
fn web_pages_run_side_by_side_and_a_phone_one_by_one() {
    let long = Traits {
        slow: Duration::from_millis(80),
        ..Traits::default()
    };
    let desk = desk(&[(WEB, long), (TWO, slow())]);
    let theme = |theme| Variant {
        theme: Some(theme),
        ..Variant::default()
    };
    let variants = vec![theme(Theme::Light), theme(Theme::Dark)];
    let id = desk.board.start(desk.order(&[WEB, TWO], variants)).unwrap();
    let run = desk.until(&id, "both pages at work", |run| {
        let plays = |at: usize| matches!(run.lanes[at].state, LaneIs::Playing { .. });
        plays(0) && plays(1)
    });
    assert_eq!(run.lanes[1].device, "web#2");
    assert_eq!(run.lanes[0].screen.as_deref(), Some("web#1"));
    let plays = |at: usize| matches!(run.lanes[at].state, LaneIs::Playing { .. });
    assert!(!(plays(2) && plays(3)));
    let run = desk.finished(&id);
    assert_eq!(run.is, RunIs::Passed);
    assert!(run.lanes.iter().all(|lane| lane.screen.is_none()));
    assert!(run.took.is_some());
}

#[test]
fn an_order_that_cannot_run_is_refused_in_words() {
    let desk = desk(&[(TWO, Traits::default()), (WEB, Traits::default())]);
    let refused = |order| desk.board.start(order).unwrap_err();
    assert!(refused(desk.order(&[], vec![])).contains("at least one device"));
    assert!(refused(desk.order(&["ios:None"], vec![])).contains("no device ios:None"));
    let mut order = desk.order(&[TWO], vec![]);
    order.scenario.apps.remove(&Platform::Ios);
    assert!(refused(order).contains("no app for ios"));
    let many = (0..30).map(|_| Variant::default()).collect();
    assert!(refused(desk.order(&[TWO], many)).contains("24 at most"));
    assert!(desk.board.result(None, "a session").is_err());
    assert_eq!(sign_in().placeholders(), ["password"]);
}
