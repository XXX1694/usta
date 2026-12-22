#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::collections::BTreeMap;
use std::fs;
use std::time::Duration;

use ade_board::{Act, DifferenceIs, Expect, LaneIs, Platform, RunIs, StepIs, Variant};
use ade_devices::{Key, Orientation, TextSize, Theme};
use support::{NINE, PASSWORD, TWO, Traits, WEB, aim, check, desk, sign_in, why};

fn dark() -> Variant {
    Variant {
        theme: Some(Theme::Dark),
        text_size: Some(TextSize::Large),
        orientation: Some(Orientation::Landscape),
        ..Variant::default()
    }
}

#[test]
fn one_failing_device_among_three_ends_its_own_lane_only_and_leaves_evidence() {
    let other_words = Traits {
        sign_in: Some("Log in"),
        ..Traits::default()
    };
    let desk = desk(&[
        (TWO, Traits::default()),
        (NINE, other_words),
        (WEB, Traits::default()),
    ]);
    let id = desk
        .board
        .start(desk.order(&[TWO, NINE, WEB], vec![]))
        .unwrap();
    let run = desk.finished(&id);

    assert_eq!(run.is, RunIs::Failed);
    let states: Vec<&LaneIs> = run.lanes.iter().map(|lane| &lane.state).collect();
    assert_eq!((states[0], states[2]), (&LaneIs::Passed, &LaneIs::Passed));
    let failed = why(states[1]);
    assert_eq!(
        failed,
        "looked for the button \"Sign in\", the screen shows \"Log in\", \"Email\", \"Password\""
    );
    let steps: Vec<StepIs> = run.lanes[1].steps.iter().map(|step| step.is).collect();
    assert_eq!(
        steps,
        [
            StepIs::Passed,
            StepIs::Failed,
            StepIs::NotReached,
            StepIs::NotReached
        ]
    );
    let result = run
        .differences
        .iter()
        .find(|it| it.is == DifferenceIs::Result);
    assert_eq!(result.map(|it| (it.step, it.lane)), Some((1, 1)));
    assert!(
        run.conclusion.contains("2 of 3 lanes"),
        "{}",
        run.conclusion
    );
    assert!(
        run.conclusion.contains("Only this device fails"),
        "{}",
        run.conclusion
    );

    let page = run.report.as_ref().unwrap();
    let html = fs::read_to_string(page).unwrap();
    assert!(html.contains("lane-2.png") && html.contains("lane-2.mp4") && html.contains("Log in"));
    let still = fs::read(run.lanes[1].still.as_ref().unwrap()).unwrap();
    assert!(still.starts_with(b"\x89PNG"));
    let film = fs::read(run.lanes[1].film.as_ref().unwrap()).unwrap();
    assert!(film.windows(4).any(|part| part == b"moov"));
    assert!(run.lanes[0].still.is_none() && run.lanes[2].film.is_none());
    let folder = page.parent().unwrap();
    assert_eq!(fs::read_dir(folder).unwrap().count(), 4);

    let text = desk.board.result(Some(&id), "").unwrap();
    assert!(text.contains("- Nine: FAILED at step 2"), "{text}");
    assert!(text.contains(page.to_str().unwrap()));
}

#[test]
fn a_secret_is_asked_for_typed_and_written_nowhere() {
    let desk = desk(&[(
        TWO,
        Traits {
            sign_in: Some("x"),
            ..Traits::default()
        },
    )]);
    let mut order = desk.order(&[TWO], vec![]);
    order.values.clear();
    let asked = desk.board.start(order).unwrap_err();
    assert!(
        asked.contains("a value for password (of the test user)"),
        "{asked}"
    );

    let id = desk.board.start(desk.order(&[TWO], vec![])).unwrap();
    let run = desk.finished(&id);
    let typed = format!("type {PASSWORD} secret true");
    assert!(desk.lines(TWO).contains(&typed));
    let folder = run.report.as_ref().unwrap().parent().unwrap().to_path_buf();
    let mut written = format!("{run:?}{}", desk.board.result(None, "a session").unwrap());
    for kind in ["report.html", "report.json"] {
        written.push_str(&fs::read_to_string(folder.join(kind)).unwrap());
    }
    assert!(!written.contains(PASSWORD) && written.contains("{password}"));
}

#[test]
fn variants_of_one_device_take_turns_and_everything_changed_is_put_back() {
    let desk = desk(&[(TWO, Traits::default())]);
    let variants = vec![Variant::default(), dark()];
    let id = desk.board.start(desk.order(&[TWO], variants)).unwrap();
    let run = desk.finished(&id);
    assert_eq!(run.is, RunIs::Passed, "{run:#?}");
    let names: Vec<&str> = run.lanes.iter().map(|lane| lane.name.as_str()).collect();
    assert_eq!(names, ["Two", "Two, dark, large text, landscape"]);
    let lines = desk.lines(TWO);
    assert_eq!(lines.iter().filter(|line| *line == "leave").count(), 1);
    let second = lines
        .iter()
        .position(|line| line.starts_with("set"))
        .unwrap();
    let kept: Vec<&str> = lines[second - 1..]
        .iter()
        .map(String::as_str)
        .filter(|line| !line.starts_with("t") && !line.starts_with("checked"))
        .collect();
    assert_eq!(
        kept,
        [
            "quit com.shop.ios",
            "set Theme(Dark)",
            "set TextSize(Large)",
            "open com.shop.ios",
            "set Orientation(Landscape)",
            "put back orientation",
            "put back text size",
            "put back theme",
            "leave",
        ]
    );
}

#[test]
fn settings_go_back_after_a_failure_a_refusal_a_stop_and_a_bug() {
    let put_back = |traits: Traits, stopped: bool| {
        let desk = desk(&[(TWO, traits)]);
        let id = desk.board.start(desk.order(&[TWO], vec![dark()])).unwrap();
        if stopped {
            desk.until(&id, "first step", |run| {
                matches!(run.lanes[0].state, LaneIs::Playing { .. })
            });
            assert!(desk.board.stop(&id));
        }
        let run = desk.finished(&id);
        let lines = desk.lines(TWO);
        let count = |start: &str| lines.iter().filter(|line| line.starts_with(start)).count();
        assert_eq!(count("set"), count("put back"), "{lines:?}");
        assert_eq!(lines.last().map(String::as_str), Some("leave"));
        (run, count("set"))
    };
    let lost = Traits {
        sign_in: Some("Log in"),
        ..Traits::default()
    };
    assert_eq!(put_back(lost, false).1, 3);

    let refusing = Traits {
        refuses: Some("text size"),
        ..Traits::default()
    };
    let (run, set) = put_back(refusing, false);
    assert_eq!(set, 1);
    assert_eq!(
        why(&run.lanes[0].state),
        "the text size could not be set: it is not known here"
    );

    let slow = Traits {
        slow: Duration::from_millis(30),
        ..Traits::default()
    };
    let (run, set) = put_back(slow, true);
    assert_eq!((run.is, set), (RunIs::Stopped, 3));
    assert!(run.conclusion.contains("was stopped"), "{}", run.conclusion);
}

#[test]
fn a_bug_in_a_driver_is_a_failed_lane_and_the_settings_still_go_back() {
    let broken = Traits {
        breaks: true,
        ..Traits::default()
    };
    let desk = desk(&[(TWO, broken), (WEB, Traits::default())]);
    let id = desk
        .board
        .start(desk.order(&[TWO, WEB], vec![dark()]))
        .unwrap();
    let run = desk.finished(&id);
    assert!(why(&run.lanes[0].state).contains("a fault of Usta"));
    assert_eq!(run.lanes[1].state, LaneIs::Passed);
    let lines = desk.lines(TWO);
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.starts_with("put back"))
            .count(),
        3
    );
}

#[test]
fn what_could_not_be_put_back_is_said() {
    let stubborn = Traits {
        keeps: Some("theme"),
        ..Traits::default()
    };
    let desk = desk(&[(TWO, stubborn)]);
    let id = desk.board.start(desk.order(&[TWO], vec![dark()])).unwrap();
    let run = desk.finished(&id);
    let left = "The theme could not be put back (the device does not answer), it was as it was.";
    assert_eq!(run.lanes[0].left_changed, [left]);
    assert!(run.conclusion.ends_with(left), "{}", run.conclusion);
}

#[test]
fn a_crash_and_a_device_that_does_not_start_are_said_in_words() {
    let desk = desk(&[
        (
            TWO,
            Traits {
                crashes: true,
                ..Traits::default()
            },
        ),
        (
            NINE,
            Traits {
                will_not_start: true,
                ..Traits::default()
            },
        ),
    ]);
    let id = desk.board.start(desk.order(&[TWO, NINE], vec![])).unwrap();
    let run = desk.finished(&id);
    assert_eq!(why(&run.lanes[0].state), "the app or the page crashed");
    assert_eq!(
        why(&run.lanes[1].state),
        "the device could not be used: it did not boot"
    );
}

#[test]
fn every_kind_of_check_compares_and_says_what_it_found() {
    let desk = desk(&[(WEB, Traits::default())]);
    let play = |step| {
        let mut order = desk.order(&[WEB], vec![]);
        order.scenario.steps.truncate(2);
        order.scenario.steps.push(step);
        let id = desk.board.start(order).unwrap();
        let run = desk.finished(&id);
        match &run.lanes[0].state {
            LaneIs::Passed => String::new(),
            other => why(other).to_owned(),
        }
    };
    let of = |role, name, expect| play(check("It is right", aim(role, name), expect));
    assert_eq!(of("text", "1 item", Expect::There), "");
    assert_eq!(of("button", "Buy", Expect::Gone), "");
    assert_eq!(of("button", "Pay", Expect::Disabled), "");
    assert_eq!(of("link", "Help", Expect::Enabled), "");
    assert_eq!(of("text", "Total", Expect::Value("12  ₸".to_owned())), "");
    assert_eq!(
        of("link", "Help", Expect::Gone),
        "the link \"Help\" should be gone and is still there"
    );
    assert_eq!(
        of("button", "Pay", Expect::Enabled),
        "the button \"Pay\" should be enabled and is disabled"
    );
    assert_eq!(
        of("text", "Total", Expect::Value("13 ₸".to_owned())),
        "the value of the text \"Total\" should be \"13 ₸\" and is \"12 ₸\""
    );
    assert_eq!(
        of("link", "Help", Expect::Value("x".to_owned())),
        "the value of the link \"Help\" should be \"x\" and is nothing"
    );
}

#[test]
fn a_platform_may_look_for_another_name_and_other_acts_reach_the_device() {
    let desk = desk(&[
        (TWO, Traits::default()),
        (
            NINE,
            Traits {
                sign_in: Some("SIGN IN NOW"),
                ..Traits::default()
            },
        ),
    ]);
    let mut order = desk.order(&[TWO, NINE], vec![]);
    let own = aim("button", "SIGN IN NOW");
    order.scenario.steps[1].own = BTreeMap::from([(Platform::Android, own)]);
    order.scenario.steps.extend([
        Act::Swipe {
            way: ade_board::Way::Up,
            by: 0.5,
            on: None,
        }
        .into(),
        Act::Press(Key::Enter).into(),
        Act::Wait(Duration::from_millis(1)).into(),
        Act::WaitFor(aim("link", "Help")).into(),
        Act::Note("It looks good".to_owned()).into(),
    ]);
    let id = desk.board.start(order).unwrap();
    let run = desk.finished(&id);
    assert_eq!(run.is, RunIs::Passed, "{run:#?}");
    assert_eq!(run.lanes[0].steps[8].is, StepIs::NotChecked);
    let by_design = |it: &ade_board::Difference| it.step == 1 && it.is == DifferenceIs::Text;
    assert!(!run.differences.iter().any(by_design), "{run:#?}");
    assert!(
        run.conclusion.contains("1 check was not compared"),
        "{}",
        run.conclusion
    );
    let lines = desk.lines(NINE);
    assert!(lines.contains(&"tap SIGN IN NOW".to_owned()), "{lines:?}");
    assert!(
        lines.contains(&"swipe (200, 600) (200, 200)".to_owned()),
        "{lines:?}"
    );
    assert!(lines.contains(&"press enter".to_owned()));
}

#[test]
fn what_differs_between_lanes_that_passed_is_said_too() {
    let desk = desk(&[
        (TWO, Traits::default()),
        (
            NINE,
            Traits {
                total: Some("12.00 ₸"),
                ..Traits::default()
            },
        ),
        (
            WEB,
            Traits {
                lacks: Some("Help"),
                ..Traits::default()
            },
        ),
    ]);
    let mut order = desk.order(&[TWO, NINE, WEB], vec![]);
    order.scenario.steps[3] = check("There is a total", aim("text", "Total"), Expect::There);
    let id = desk.board.start(order).unwrap();
    let run = desk.finished(&id);
    assert_eq!(run.is, RunIs::Passed);
    let said: Vec<&str> = run.differences.iter().map(|it| it.words.as_str()).collect();
    assert!(
        said.contains(&"Nine shows \"Total, 12.00 ₸\", the others \"Total, 12 ₸\"."),
        "{said:?}"
    );
    assert!(
        said.contains(&"Web page does not show \"Help\", the others do."),
        "{said:?}"
    );
    let mut once = said.clone();
    once.sort_unstable();
    once.dedup();
    assert_eq!(once.len(), said.len(), "the same words are said once");
    assert!(
        run.conclusion.contains("differences, the first at step"),
        "{}",
        run.conclusion
    );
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
