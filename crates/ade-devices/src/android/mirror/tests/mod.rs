#![allow(clippy::unwrap_used)]

mod phone;
#[path = "../../../../../ade-core/tests/shared/script.rs"]
pub(super) mod script;
pub(super) mod stream;

use std::time::Duration;

use self::phone::{Phone, until};
use self::stream::Sent;
use super::installed::Dialect;
use crate::live::{Act, Live, Pace, Phase, Pixels, Place, State, Touch};

const STILL: (u32, u32) = (100, 200);

fn name(live: &Live) -> String {
    live.status().borrow().source.name.clone()
}

fn why(live: &Live) -> String {
    let source = live.status().borrow().source.clone();
    source.not_the_best.unwrap_or_default()
}

fn shade(live: &Live) -> Option<u8> {
    let picture = live.pictures().borrow().clone()?;
    match &picture.pixels {
        Pixels::Rgba { memory, .. } => memory.bytes().first().copied(),
        _ => None,
    }
}

fn size(live: &Live) -> Option<(u32, u32)> {
    live.pictures()
        .borrow()
        .as_ref()
        .map(|picture| picture.size)
}

fn watched(phone: &Phone) -> Live {
    let live = phone.live();
    live.pace(Pace::Full);
    live
}

fn streaming(phone: &Phone, shown: u8) -> Live {
    let live = watched(phone);
    phone.opens(&[
        Sent::Size(8, 16),
        Sent::Settings(b"s"),
        Sent::Whole(0, &[8, 16, shown]),
    ]);
    until("the stream", || shade(&live) == Some(shown));
    live
}

#[test]
fn the_stream_takes_over_from_the_stills_and_leaves_nothing_behind() {
    for (version, dialect) in [
        ("3.3.4", Dialect::SizeAtTheStart),
        ("5.2", Dialect::SizeOnTheWay),
    ] {
        let phone = Phone::with(version, dialect);
        let live = watched(&phone);
        assert_eq!(
            why(&live),
            "The live stream of the phone is starting, screenshots for now"
        );
        until("a still", || size(&live) == Some(STILL));
        phone.opens(&[
            Sent::Size(8, 16),
            Sent::Settings(b"s"),
            Sent::Whole(0, &[8, 16, 5]),
            Sent::Change(1, &[8, 16, 6]),
        ]);
        until("the stream", || shade(&live) == Some(6));
        assert_eq!(
            (name(&live).as_str(), why(&live)),
            ("Phone stream", String::new())
        );
        assert_eq!(live.status().borrow().state, State::Live);

        let started = phone.server_args();
        for word in [
            version,
            "com.genymobile.scrcpy.Server",
            "tunnel_forward=true",
            "control=false",
            "audio=false",
        ] {
            assert!(started.contains(word), "{word} in {started}");
        }
        assert_eq!(
            phone.tunnels(),
            0,
            "the tunnel goes once the stream is there"
        );
        assert_eq!(phone.jars(), 1);
        assert!(phone.server_runs());

        live.close();
        until("the end of the server", || !phone.server_runs());
        until("the end of its file", || phone.jars() == 0);
        assert_eq!(phone.tunnels(), 0);
    }
}

#[test]
fn no_still_is_taken_while_the_stream_runs_and_a_touch_goes_through_adb() {
    let phone = Phone::with("5.2", Dialect::SizeOnTheWay);
    let live = streaming(&phone, 1);
    let hand = live.hand();
    let tap = |at: Place| {
        for phase in [Phase::Down, Phase::Up] {
            hand.send(Act::Touch(Touch::one(phase, at)));
        }
    };
    tap(Place::new(0.5, 0.25));
    until("the touch", || {
        phone.has_called("shell input tap 540 600", 1)
    });
    let stills = phone.calls_of("exec-out screencap -p");

    phone.plays(&[
        Sent::Size(16, 8),
        Sent::Settings(b"t"),
        Sent::Whole(9, &[16, 8, 2]),
    ]);
    until("the turned phone", || size(&live) == Some((16, 8)));
    tap(Place::new(0.5, 0.25));
    until("the touch on it", || {
        phone.has_called("shell input tap 1200 270", 1)
    });
    assert_eq!(phone.calls_of("exec-out screencap -p"), stills);
    live.close();
}

#[test]
fn a_server_that_dies_gives_way_to_the_stills_and_comes_back() {
    let phone = Phone::with("5.2", Dialect::SizeOnTheWay);
    let live = streaming(&phone, 1);
    phone.hangs_up();
    until("the reason", || {
        why(&live) == "The live stream of the phone broke off, screenshots for now"
    });
    until("the stills again", || size(&live) == Some(STILL));
    assert_eq!(live.status().borrow().state, State::Live);
    phone.opens(&[
        Sent::Size(8, 16),
        Sent::Settings(b"s"),
        Sent::Whole(0, &[8, 16, 3]),
    ]);
    until("the stream again", || shade(&live) == Some(3));
    assert_eq!(why(&live), "");
    live.close();
    until("no server", || !phone.server_runs());
}

#[test]
fn a_garbled_stream_is_left_for_the_stills() {
    let phone = Phone::with("5.2", Dialect::SizeOnTheWay);
    let live = watched(&phone);
    phone.says(b"h265 and more");
    until("the reason", || {
        why(&live) == "The live stream of the phone broke off, screenshots for now"
    });
    until("a still", || size(&live) == Some(STILL));
    live.close();
    until("no server", || !phone.server_runs());
}

#[test]
fn a_server_of_another_version_is_asked_again_with_its_own() {
    let phone = Phone::with("3.3.4", Dialect::SizeAtTheStart).named("4.0");
    let live = streaming(&phone, 7);
    assert!(
        phone.server_args().contains(" 3.3.4 "),
        "{}",
        phone.server_args()
    );
    live.close();
    until("no file", || phone.jars() == 0);
}

#[test]
fn a_scrcpy_that_nobody_knows_is_not_spoken_with() {
    for (version, told) in [
        (
            "6.0",
            "This scrcpy is newer than Usta knows, screenshots instead",
        ),
        (
            "1.25",
            "This scrcpy is too old for Usta, screenshots instead",
        ),
    ] {
        let phone = Phone::with(version, Dialect::SizeOnTheWay);
        let live = watched(&phone);
        until("the reason", || why(&live) == told);
        until("a still", || size(&live) == Some(STILL));
        assert_eq!(phone.calls_of("push"), 0, "it is not even started");
        live.close();
    }
}

#[test]
fn without_scrcpy_there_are_stills_and_a_look_again_when_it_is_opened_anew() {
    let phone = Phone::with("5.2", Dialect::SizeOnTheWay);
    phone.is_uninstalled();
    let live = watched(&phone);
    assert_eq!(
        why(&live),
        "A phone has no live stream without scrcpy on this Mac, screenshots instead"
    );
    until("a still", || size(&live) == Some(STILL));
    assert_eq!(phone.calls_of("push"), 0);

    phone.is_installed();
    live.restart();
    phone.opens(&[
        Sent::Size(8, 16),
        Sent::Settings(b"s"),
        Sent::Whole(0, &[8, 16, 4]),
    ]);
    until("the stream", || shade(&live) == Some(4));
    live.close();
}

#[test]
fn a_server_that_does_not_start_is_tried_a_few_times_and_then_left() {
    let phone = Phone::with("5.2", Dialect::SizeOnTheWay);
    phone.breaks("java.lang.SecurityException");
    let live = watched(&phone);
    until("the first reason", || {
        why(&live) == "scrcpy did not start on the phone, screenshots for now"
    });
    until("a still", || size(&live) == Some(STILL));
    until("the last reason", || {
        why(&live) == "scrcpy did not start on the phone, screenshots instead"
    });
    assert_eq!(phone.calls_of("push"), 3);
    assert_eq!(phone.tunnels(), 0);
    until("no file", || phone.jars() == 0);
    live.close();
}

#[test]
fn a_screen_that_nobody_watches_ends_the_server_after_a_while() {
    let phone = Phone::with("5.2", Dialect::SizeOnTheWay);
    let live = streaming(&phone, 1);
    live.pace(Pace::Paused);
    phone.plays(&[Sent::Change(1, &[8, 16, 9])]);
    until("the end of the server", || !phone.server_runs());
    assert_eq!(shade(&live), Some(1), "nothing is drawn for nobody");
    assert_eq!(why(&live), "", "a rest is no fault");

    live.pace(Pace::Full);
    phone.opens(&[
        Sent::Size(8, 16),
        Sent::Settings(b"s"),
        Sent::Whole(0, &[8, 16, 2]),
    ]);
    until("the stream again", || shade(&live) == Some(2));
    live.close();
}

#[test]
fn a_screen_at_the_edge_is_drawn_seldom_and_the_newest_picture_is_not_lost() {
    let phone = Phone::with("5.2", Dialect::SizeOnTheWay);
    let live = streaming(&phone, 0);
    live.pace(Pace::Low);
    let first = live.pictures().borrow().as_ref().map(|shown| shown.number);
    let all: Vec<[u8; 3]> = (1..=60).map(|shown| [8, 16, shown]).collect();
    let sent = all.iter().map(|one| Sent::Change(u64::from(one[2]), one));
    phone.plays(&sent.collect::<Vec<_>>());
    until("the newest", || shade(&live) == Some(60));
    let last = live.pictures().borrow().as_ref().map(|shown| shown.number);
    let drawn = last.zip(first).map(|(last, first)| last - first);
    assert!(drawn.is_some_and(|drawn| drawn < 30), "{drawn:?} of 60");
    live.close();
}
