#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use ade_devices::DeviceError;
use ade_devices::live::{
    Act, Feed, Grip, Key, Live, Memory, Pace, Phase, Picture, Place, Press, Roll, Source, State,
    Touch, Wheel,
};

type Carried = Arc<Mutex<Vec<(Act, Instant)>>>;

fn phone() -> Source {
    let grip = Grip {
        fingers: 2,
        types: true,
        ..Grip::default()
    };
    Source::best("A stream", grip)
}

fn open(slowness: Duration) -> (Live, Feed, Carried) {
    let carried = Carried::default();
    let notes = Arc::clone(&carried);
    let (live, feed) = Live::open("A phone", phone(), move |act, _| {
        notes.lock().unwrap().push((act, Instant::now()));
        thread::sleep(slowness);
        Ok(())
    });
    (live, feed, carried)
}

fn touch(phase: Phase, y: f32) -> Act {
    Act::Touch(Touch::one(phase, Place::new(0.5, y)))
}

fn phases(carried: &Carried) -> Vec<Phase> {
    carried
        .lock()
        .unwrap()
        .iter()
        .filter_map(|(act, _)| match act {
            Act::Touch(touch) => Some(touch.phase),
            _ => None,
        })
        .collect()
}

fn wait_for(what: &str, done: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !done() {
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        thread::sleep(Duration::from_millis(2));
    }
}

fn picture() -> Picture {
    Picture::rgba(Arc::new(Memory::blank(64).unwrap()), (4, 4), 16).unwrap()
}

#[test]
fn a_late_viewer_sees_the_newest_picture_and_the_state() {
    let (live, feed, _) = open(Duration::ZERO);
    assert!(matches!(live.status().borrow().state, State::Starting(_)));
    assert!(live.pictures().borrow().is_none());

    feed.show(picture());
    feed.show(picture());

    let pictures = live.pictures();
    assert_eq!(pictures.borrow().as_ref().unwrap().number, 2);
    assert_eq!(live.status().borrow().state, State::Live);
    assert_eq!(live.model(), "A phone");
}

#[test]
fn a_lost_stream_comes_back_with_the_next_picture_and_a_closed_one_never() {
    let (live, feed, _) = open(Duration::ZERO);
    feed.say(State::Lost {
        why: "the emulator does not answer".to_owned(),
        retrying: true,
    });
    feed.show(picture());
    assert_eq!(live.status().borrow().state, State::Live);

    live.close();
    feed.show(picture());
    feed.say(State::Live);

    assert!(matches!(live.status().borrow().state, State::Closed(_)));
    assert_eq!(live.pictures().borrow().as_ref().unwrap().number, 1);
    assert!(feed.wish().closed);
}

#[test]
fn a_resting_source_wakes_at_once_when_somebody_looks() {
    let (live, feed, _) = open(Duration::ZERO);
    let known = feed.wish();
    assert_eq!(known.pace, Pace::Paused);
    let started = Instant::now();
    assert_eq!(feed.rest(known, Duration::from_millis(20)), known);
    assert!(started.elapsed() >= Duration::from_millis(20));

    let looking = thread::spawn(move || {
        thread::sleep(Duration::from_millis(30));
        live.pace(Pace::Full);
        thread::sleep(Duration::from_millis(200));
        drop(live);
    });
    let started = Instant::now();
    let mut wish = feed.rest(known, Duration::from_secs(20));
    assert_eq!(wish.pace, Pace::Full);
    assert!(started.elapsed() < Duration::from_secs(2));
    while !wish.closed {
        let waited = started.elapsed() < Duration::from_secs(10);
        assert!(waited, "nobody holds the screen any more");
        wish = feed.rest(wish, Duration::from_secs(1));
    }
    looking.join().unwrap();
}

#[test]
fn moves_go_at_most_120_times_a_second_and_the_last_one_is_not_lost() {
    let (live, _feed, carried) = open(Duration::ZERO);
    let hand = live.hand();
    let started = Instant::now();
    hand.send(touch(Phase::Down, 0.0));
    let mut sent = 0;
    while started.elapsed() < Duration::from_millis(250) {
        sent += 1;
        hand.send(touch(Phase::Move, sent as f32 / 10_000.0));
        thread::sleep(Duration::from_micros(500));
    }
    hand.send(touch(Phase::Up, 1.0));
    wait_for("the lift", || phases(&carried).last() == Some(&Phase::Up));

    let carried = carried.lock().unwrap();
    let moves = carried.len() - 2;
    let most = started.elapsed().as_secs_f32() * 120.0 + 2.0;
    assert!(moves as f32 <= most, "{moves} moves");
    assert!(moves < sent);
    let Act::Touch(last) = &carried[carried.len() - 2].0 else {
        panic!("not a touch");
    };
    assert_eq!(last.first.y, sent as f32 / 10_000.0);
}

#[test]
fn a_slow_device_skips_moves_but_never_a_lift_or_a_key() {
    let (live, _feed, carried) = open(Duration::from_millis(30));
    let hand = live.hand();
    let started = Instant::now();
    for _ in 0..3 {
        hand.send(touch(Phase::Down, 0.5));
        for step in 0..50 {
            hand.send(touch(Phase::Move, step as f32 / 50.0));
        }
        hand.send(touch(Phase::Up, 1.0));
        hand.send(Act::Press(Press::plain(Key::Enter)));
        hand.send(Act::Text("да".to_owned()));
        hand.send(Act::Text("!".to_owned()));
    }
    assert!(
        started.elapsed() < Duration::from_millis(25),
        "the caller waited for the device"
    );
    wait_for("everything", || carried.lock().unwrap().len() >= 15);
    let carried = carried.lock().unwrap();
    let ups = |wanted: fn(&Act) -> bool| carried.iter().filter(|(act, _)| wanted(act)).count();
    assert_eq!(
        ups(|act| matches!(act, Act::Touch(touch) if touch.phase == Phase::Up)),
        3
    );
    assert_eq!(ups(|act| matches!(act, Act::Press(_))), 3);
    assert_eq!(ups(|act| *act == Act::Text("да!".to_owned())), 3);
}

#[test]
fn a_finger_that_is_down_is_lifted_when_the_view_lets_go_or_the_screen_closes() {
    let (live, _feed, carried) = open(Duration::ZERO);
    live.hand().send(touch(Phase::Down, 0.5));
    live.hand().let_go();
    live.hand().let_go();
    wait_for("the first lift", || {
        phases(&carried) == [Phase::Down, Phase::Cancel]
    });
    live.hand().send(touch(Phase::Down, 0.5));
    live.close();
    wait_for("the second lift", || {
        phases(&carried) == [Phase::Down, Phase::Cancel, Phase::Down, Phase::Cancel]
    });
    live.hand().send(touch(Phase::Down, 0.5));
    thread::sleep(Duration::from_millis(30));
    assert_eq!(phases(&carried).len(), 4);
}

#[test]
fn a_notch_of_a_mouse_wheel_is_a_short_drag_that_ends_by_itself() {
    let (live, _feed, carried) = open(Duration::ZERO);
    live.hand().send(Act::Wheel(Wheel {
        at: Place::MIDDLE,
        by: (0.0, -0.1),
        roll: Roll::Notch,
    }));
    wait_for("the lift", || {
        let phases = phases(&carried);
        phases.first() == Some(&Phase::Down) && phases.last() == Some(&Phase::Up)
    });
}

#[test]
fn what_the_device_refused_is_told_once_and_forgotten_when_it_works_again() {
    let broken = Arc::new(Mutex::new(true));
    let state = Arc::clone(&broken);
    let (live, _feed) = Live::open("", phone(), move |_, _| {
        if *state.lock().unwrap() {
            return Err(DeviceError::Refused("the device is offline".to_owned()));
        }
        Ok(())
    });
    let trouble = live.hand().trouble();
    live.hand().send(touch(Phase::Down, 0.5));
    wait_for("the trouble", || trouble.borrow().is_some());
    assert_eq!(trouble.borrow().as_deref(), Some("the device is offline"));
    *broken.lock().unwrap() = false;
    live.hand().send(touch(Phase::Up, 0.5));
    wait_for("the end of the trouble", || trouble.borrow().is_none());
}

#[test]
fn a_guest_that_rests_or_leaves_takes_the_pictures_from_nobody() {
    let (live, feed, _) = open(Duration::ZERO);
    let (first, second) = (live.guest(), live.guest());
    first.pace(Pace::Full);
    second.pace(Pace::Paused);
    assert_eq!(feed.wish().pace, Pace::Full);
    second.pace(Pace::Low);
    first.pace(Pace::Paused);
    assert_eq!(feed.wish().pace, Pace::Low);

    first.pace(Pace::Full);
    first.close();
    first.pace(Pace::Full);
    assert_eq!(feed.wish().pace, Pace::Low);
    assert!(!feed.is_over());
    drop(second);
    assert_eq!(feed.wish().pace, Pace::Paused);

    let third = live.guest();
    third.hold().take_over();
    assert!(live.hold().is_held());
    live.close();
    let state = third.status().borrow().state.clone();
    assert!(matches!(state, State::Closed(_)), "{state:?}");
}
