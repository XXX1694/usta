use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use ade_devices::DeviceError;
use ade_devices::live::{
    Act, Calm, Feed, Grip, Handed, Live, Memory, Phase, Picture, Place, Rest, Source, Touch,
};

const SIDE: usize = 192;
const HELD: Duration = Duration::from_millis(5);

struct Glass {
    live: Live,
    feed: Feed,
    heard: Arc<Mutex<Vec<Act>>>,
}

fn glass(refuses: Option<Phase>) -> Glass {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let noting = Arc::clone(&heard);
    let grip = Grip {
        fingers: 1,
        types: true,
        ..Grip::default()
    };
    let (live, feed) = Live::open("", Source::best("fake", grip), move |act, _| {
        let refused = matches!(&act, Act::Touch(touch) if Some(touch.phase) == refuses);
        noting.lock().unwrap().push(act);
        if refused {
            return Err(DeviceError::Refused("not now".to_owned()));
        }
        Ok(())
    });
    Glass { live, feed, heard }
}

fn show(feed: &Feed, dots: impl Fn(usize, usize) -> u8) {
    let mut bytes = vec![255_u8; SIDE * SIDE * 4];
    for y in 0..SIDE {
        for x in 0..SIDE {
            let at = (y * SIDE + x) * 4;
            bytes[at..at + 3].fill(dots(x, y));
        }
    }
    let memory = Arc::new(Memory::holding(&bytes).unwrap());
    feed.show(Picture::rgba(memory, (SIDE as u32, SIDE as u32), SIDE * 4).unwrap());
}

fn block(from: usize, side: usize) -> impl Fn(usize, usize) -> u8 {
    move |x, y| {
        let inside = (from..from + side).contains(&x) && (from..from + side).contains(&y);
        if inside { 0 } else { 200 }
    }
}

fn calm() -> Calm {
    Calm {
        react: Duration::from_millis(200),
        quiet: Duration::from_millis(80),
        most: Duration::from_millis(600),
        doubt: Duration::from_millis(400),
    }
}

#[test]
#[ignore = "sharp: wants the Mac for itself, scripts/check.sh runs it last"]
fn sharp_a_screen_is_quiet_a_moment_after_its_last_strong_change() {
    let Glass { live, feed, .. } = glass(None);
    show(&feed, |_, _| 200);
    let mut attention = live.attend();
    attention.before_the_act();
    let moving = thread::spawn(move || {
        for step in 1..=10 {
            thread::sleep(Duration::from_millis(15));
            show(&feed, block(step * 10, 60));
        }
        (Instant::now(), feed)
    });
    let rest = attention.until_quiet(calm());
    let ended = Instant::now();
    let (last, _feed) = moving.join().unwrap();
    assert_eq!(rest, Rest::Quiet { moved: true });
    let waited = ended.duration_since(last);
    assert!((60..200).contains(&waited.as_millis()), "{waited:?}");
}

#[test]
#[ignore = "sharp: wants the Mac for itself, scripts/check.sh runs it last"]
fn sharp_a_screen_that_does_not_react_and_a_blinking_caret_cost_little() {
    let Glass { live, feed, .. } = glass(None);
    show(&feed, |_, _| 200);
    let mut attention = live.attend();
    attention.before_the_act();
    let begun = Instant::now();
    assert_eq!(attention.until_quiet(calm()), Rest::Quiet { moved: false });
    assert!((190..320).contains(&begun.elapsed().as_millis()));

    attention.before_the_act();
    let blinking = thread::spawn(move || {
        for step in 0..12 {
            thread::sleep(Duration::from_millis(20));
            show(&feed, block(50, if step % 2 == 0 { 3 } else { 0 }));
        }
    });
    let begun = Instant::now();
    assert_eq!(attention.until_quiet(calm()), Rest::Quiet { moved: false });
    assert!(begun.elapsed() < Duration::from_millis(320));
    blinking.join().unwrap();
}

#[test]
#[ignore = "sharp: wants the Mac for itself, scripts/check.sh runs it last"]
fn sharp_a_change_that_comes_late_is_waited_for_when_there_is_a_doubt() {
    let Glass { live, feed, .. } = glass(None);
    show(&feed, |_, _| 200);
    let mut attention = live.attend();
    attention.before_the_act();
    let late = thread::spawn(move || {
        thread::sleep(Duration::from_millis(260));
        show(&feed, block(20, 100));
        feed
    });
    assert_eq!(attention.until_quiet(calm()), Rest::Quiet { moved: false });
    assert!(attention.stirs_within(calm().doubt));
    let _feed = late.join().unwrap();
    let begun = Instant::now();
    assert!(!attention.stirs_within(Duration::from_millis(50)));
    assert!(begun.elapsed() >= Duration::from_millis(50));
}

#[test]
fn a_scroll_bar_that_fades_at_the_edge_is_no_change_of_the_page() {
    let Glass { live, feed, .. } = glass(None);
    let bar = |x: usize| x >= SIDE - 4;
    show(&feed, move |x, _| if bar(x) { 120 } else { 200 });
    let mut attention = live.attend();
    attention.before_the_act();
    show(&feed, |_, _| 200);
    assert!(!attention.has_stirred());
    show(&feed, block(20, 100));
    assert!(attention.has_stirred());
}

#[test]
#[ignore = "sharp: wants the Mac for itself, scripts/check.sh runs it last"]
fn sharp_a_video_does_not_make_it_wait_for_ever_and_no_picture_is_said() {
    let Glass { live, feed, .. } = glass(None);
    let mut attention = live.attend();
    attention.before_the_act();
    assert_eq!(attention.until_quiet(calm()), Rest::Blind);
    show(&feed, |_, _| 200);
    attention.before_the_act();
    let playing = thread::spawn(move || {
        for step in 0..60 {
            thread::sleep(Duration::from_millis(15));
            show(&feed, block(step * 2, 60));
        }
    });
    let begun = Instant::now();
    assert_eq!(attention.until_quiet(calm()), Rest::Moving);
    assert!((590..800).contains(&begun.elapsed().as_millis()));
    playing.join().unwrap();
}

#[test]
fn ustas_touch_is_answered_when_it_is_done_and_is_not_the_persons() {
    let Glass { live, feed, heard } = glass(None);
    let at = Place::new(0.25, 0.75);
    assert!(matches!(live.tap_for_usta(at, HELD), Ok(Handed::NotNow)));
    show(&feed, |_, _| 200);
    assert!(
        matches!(live.tap_for_usta(at, HELD), Ok(Handed::NotNow)),
        "nobody keeps it awake"
    );
    let _attention = live.attend();
    assert!(matches!(live.tap_for_usta(at, HELD), Ok(Handed::Done)));
    let touch = |phase| Act::Touch(Touch::one(phase, at));
    assert_eq!(
        *heard.lock().unwrap(),
        [touch(Phase::Down), touch(Phase::Up)]
    );
    assert!(matches!(live.type_for_usta("да"), Ok(Handed::Done)));
    assert_eq!(
        heard.lock().unwrap().last(),
        Some(&Act::Text("да".to_owned()))
    );
    assert!(!live.hold().is_held() && live.hold().touches() == 0);
    assert!(live.swipe_for_usta(at, Place::MIDDLE).is_ok());
    let heard = heard.lock().unwrap();
    assert_eq!(
        heard.last(),
        Some(&Act::Touch(Touch::one(Phase::Up, Place::MIDDLE)))
    );
    assert!(live.hand().trouble().borrow().is_none());
}

#[test]
fn a_hand_that_cannot_press_leaves_it_to_the_old_way_but_a_lost_lift_is_an_error() {
    let refusing = glass(Some(Phase::Down));
    show(&refusing.feed, |_, _| 200);
    let _attention = refusing.live.attend();
    let tapped = refusing.live.tap_for_usta(Place::MIDDLE, HELD);
    assert!(matches!(tapped, Ok(Handed::NotNow)));

    let losing = glass(Some(Phase::Up));
    show(&losing.feed, |_, _| 200);
    let _attention = losing.live.attend();
    assert!(losing.live.tap_for_usta(Place::MIDDLE, HELD).is_err());
    let last = losing.heard.lock().unwrap().last().cloned();
    assert_eq!(
        last,
        Some(Act::Touch(Touch::one(Phase::Cancel, Place::MIDDLE)))
    );
}

fn a_long_tap_with_a_person_in_the_middle() -> (Glass, bool) {
    let glass = glass(None);
    show(&glass.feed, |_, _| 200);
    let _attention = glass.live.attend();
    let tapping = {
        let live = glass.live.clone();
        thread::spawn(move || {
            let tapped = live.tap_for_usta(Place::new(0.2, 0.2), Duration::from_millis(400));
            tapped.is_ok()
        })
    };
    let begun = Instant::now();
    while glass.heard.lock().unwrap().is_empty() {
        assert!(begun.elapsed() < Duration::from_secs(5), "no press");
        thread::sleep(Duration::from_millis(2));
    }
    let person = |phase, y| Act::Touch(Touch::one(phase, Place::new(0.8, y)));
    glass.live.hand().send(person(Phase::Down, 0.8));
    let was_tapped = tapping.join().unwrap();
    glass.live.hand().send(person(Phase::Move, 0.5));
    glass.live.hand().send(person(Phase::Up, 0.5));
    let begun = Instant::now();
    while glass.heard.lock().unwrap().last() != Some(&person(Phase::Up, 0.5)) {
        assert!(begun.elapsed() < Duration::from_secs(5), "no lift");
        thread::sleep(Duration::from_millis(2));
    }
    (glass, was_tapped)
}

#[test]
fn usta_never_lifts_the_finger_of_a_person_who_came_in_between() {
    let (glass, was_tapped) = a_long_tap_with_a_person_in_the_middle();
    let at = |phase, x, y| Act::Touch(Touch::one(phase, Place::new(x, y)));
    assert_eq!(
        *glass.heard.lock().unwrap(),
        [
            at(Phase::Down, 0.2, 0.2),
            at(Phase::Cancel, 0.2, 0.2),
            at(Phase::Down, 0.8, 0.8),
            at(Phase::Move, 0.8, 0.5),
            at(Phase::Up, 0.8, 0.5),
        ]
    );
    assert!(!was_tapped, "a tap that was taken away is no tap");
}

#[test]
fn usta_does_not_press_beside_a_finger_of_the_person() {
    let Glass { live, feed, heard } = glass(None);
    show(&feed, |_, _| 200);
    let _attention = live.attend();
    let person = |phase| Act::Touch(Touch::one(phase, Place::MIDDLE));
    live.hand().send(person(Phase::Down));
    assert!(live.tap_for_usta(Place::new(0.2, 0.2), HELD).is_err());
    assert_eq!(*heard.lock().unwrap(), [person(Phase::Down)]);

    live.hand().send(person(Phase::Up));
    let tapped = live.tap_for_usta(Place::new(0.2, 0.2), HELD);
    assert!(matches!(tapped, Ok(Handed::Done)));
}
