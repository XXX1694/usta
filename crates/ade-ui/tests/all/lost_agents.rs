use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_bridge::{Bridge, Falls, Part, Unguarded};
use ade_host::Place;
use ade_ui::{ids, toasts};
use chrono::{Local, TimeDelta, TimeZone as _};
use gpui_kit::{TestAppContext, VisualTestContext};
use tokio::sync::watch;

use crate::support::settings::click;
use crate::support::stored::{Stand, stand, stand_at_a_host};
use crate::support::{frame, wait_until};

const LOST: &str = "Usta lost the agents for a moment";
const ONE: &str = "Usta does not hear one of the agents";
const DEAF: &str = "Usta does not hear the agents yet";
const CHANGED: &str = "Something changed how agents reach Usta";
const HOUR: Duration = Duration::from_secs(3_600);

fn told(stand: &Stand, cx: &mut VisualTestContext) -> Option<String> {
    stand.cockpit.update(cx, |cockpit, cx| {
        let fault = cockpit.fault_of_the_app(cx)?;
        Some(fault.headline().to_owned())
    })
}

#[gpui_kit::test]
fn a_bridge_that_fell_is_one_line_in_the_window_however_often(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
    stand.opens(cx);
    let (falls, heard) = watch::channel(Falls::default());
    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.hears(heard, cx));
    frame(cx);
    assert_eq!(told(&stand, cx), None);

    let began = Instant::now();
    let falls_at = |at: Instant| {
        falls.send_modify(|falls| {
            falls.fell(Part::Engine, "index out of bounds", at);
            falls.stands(Part::Engine);
        });
    };
    for _ in 0..20 {
        falls_at(began);
        frame(cx);
    }
    wait_until(cx, "the line", |cx| told(&stand, cx).is_some());
    assert_eq!(told(&stand, cx).as_deref(), Some(LOST));
    assert!(cx.update(|_, cx| toasts::shown(cx)).is_empty(), "no toasts");

    click(ids::BAR_FAULT, cx);
    click(ids::STRIP_CLOSE, cx);
    falls_at(began);
    frame(cx);
    assert_eq!(told(&stand, cx), None, "the same trouble was put away");

    falls_at(began + HOUR);
    wait_until(cx, "the news of another day", |cx| {
        told(&stand, cx).as_deref() == Some(LOST)
    });

    falls.send_modify(|falls| falls.fell(Part::Engine, "again", began + HOUR));
    wait_until(cx, "the silence to be told", |cx| {
        cx.executor().advance_clock(Duration::from_secs(1));
        told(&stand, cx).as_deref() == Some(DEAF)
    });
    falls.send_modify(|falls| falls.stands(Part::Engine));
    wait_until(cx, "the voices to come back", |cx| {
        told(&stand, cx).as_deref() == Some(LOST)
    });
}

#[gpui_kit::test]
fn a_single_session_that_stays_silent_is_not_called_heard_again(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
    stand.opens(cx);
    let (falls, heard) = watch::channel(Falls::default());
    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.hears(heard, cx));
    frame(cx);
    falls.send_modify(|falls| falls.fell(Part::Session, "why", Instant::now()));
    wait_until(cx, "the silent one to be told", |cx| {
        cx.executor().advance_clock(Duration::from_secs(1));
        told(&stand, cx).as_deref() == Some(ONE)
    });
    falls.send_modify(|falls| falls.stands(Part::Session));
    wait_until(cx, "it to be heard again", |cx| {
        told(&stand, cx).as_deref() == Some(LOST)
    });
    let later = Instant::now() + HOUR;
    falls.send_modify(|falls| falls.fell(Part::Session, "again", later));
    wait_until(cx, "another silence to be told", |cx| {
        cx.executor().advance_clock(Duration::from_secs(1));
        told(&stand, cx).as_deref() == Some(ONE)
    });
}

#[gpui_kit::test]
fn a_changed_address_is_one_line_until_the_person_takes_it_away(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
    stand.opens(cx);
    let (falls, heard) = watch::channel(Falls::default());
    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.hears(heard, cx));
    frame(cx);
    falls.send_modify(|falls| {
        falls.address_changed(true);
    });
    wait_until(cx, "the change to be told", |cx| {
        told(&stand, cx).as_deref() == Some(CHANGED)
    });
    assert!(cx.update(|_, cx| toasts::shown(cx)).is_empty());
    falls.send_modify(|falls| {
        falls.address_changed(false);
    });
    frame(cx);
    assert_eq!(told(&stand, cx).as_deref(), Some(CHANGED), "it was changed");
    click(ids::BAR_FAULT, cx);
    click(ids::STRIP_CLOSE, cx);
    assert_eq!(told(&stand, cx), None);
    falls.send_modify(|falls| {
        falls.address_changed(true);
    });
    wait_until(cx, "another change to be told", |cx| {
        told(&stand, cx).as_deref() == Some(CHANGED)
    });
}

#[gpui_kit::test]
fn a_window_learns_that_the_socket_of_its_host_was_taken_away(cx: &mut TestAppContext) {
    let (stand, cx) = stand_at_a_host(cx);
    stand.opens(cx);
    let host = stand.host.clone().unwrap();
    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.hears(host.falls(), cx));
    let socket = Place::of(&stand.folder.path().join("data")).bridge();
    wait_until(cx, "the host to stand at its socket", |_| socket.exists());
    assert_eq!(told(&stand, cx), None);
    std::fs::remove_file(&socket).unwrap();
    wait_until(cx, "the loss to be told", |cx| {
        told(&stand, cx).as_deref() == Some(CHANGED)
    });
    assert!(socket.exists(), "it stands there again");
}

fn rest(minutes: i64) -> Unguarded {
    let from = Local.with_ymd_and_hms(2026, 12, 25, 10, 0, 0).unwrap();
    let from = from.to_utc() + TimeDelta::minutes(minutes);
    Unguarded {
        from,
        until: from + TimeDelta::minutes(1),
    }
}

fn advised(stand: &Stand, cx: &mut VisualTestContext) -> Option<String> {
    stand.cockpit.update(cx, |cockpit, cx| {
        let fault = cockpit.fault_of_the_app(cx)?;
        Some(fault.advice().to_owned())
    })
}

#[gpui_kit::test]
fn a_time_without_guards_is_told_until_the_person_takes_it_away(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
    stand.opens(cx);
    let (falls, heard) = watch::channel(Falls::default());
    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.hears(heard, cx));
    frame(cx);
    let tells = |minutes: i64, when: &str, cx: &mut VisualTestContext| {
        falls.send_modify(|falls| {
            falls.rested(&[rest(minutes)]);
        });
        wait_until(cx, when, |cx| {
            advised(&stand, cx).is_some_and(|told| told.contains(when))
        });
    };
    tells(0, "from 10:00 to 10:01.", cx);
    tells(60, "from 11:00 to 11:01 and once before.", cx);
    click(ids::BAR_FAULT, cx);
    click(ids::STRIP_CLOSE, cx);
    assert_eq!(told(&stand, cx), None);
    tells(120, "from 12:00 to 12:01.", cx);
}

#[gpui_kit::test]
fn the_window_lets_the_agents_in_once_it_is_ready(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
    stand.opens(cx);
    let home = stand.folder.path().to_path_buf();
    let toolbox = Arc::new(ade_mcp::Toolbox::new(stand.bus.clone(), &home));
    let bridge = stand
        .runtime
        .block_on(Bridge::start_unannounced(&home, stand.bus.clone(), toolbox))
        .unwrap();
    let endpoint = bridge.forwarder().endpoint.clone();
    assert!(!endpoint.exists());
    let address = bridge.address();
    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.lets_agents_in(address, cx));
    wait_until(cx, "the address to be there", |_| endpoint.exists());
}
