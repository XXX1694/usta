#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, Cause, Limit, Trouble, time};
use ade_ui::cockpit::Change;
use chrono::TimeDelta;
use gpui_kit::TestAppContext;

use support::failing::headline;
use support::{cockpit, feed, frame, open, open_session, project};

#[gpui_kit::test]
fn a_reset_the_mac_slept_through_is_told_within_a_minute(cx: &mut TestAppContext) {
    let start = time::now();
    time::hold(start);
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let mut session = support::session(&harbor, "Fix the total", AgentStatus::NeedsYou);
    session.trouble = Some(
        Trouble::new(Cause::Limit(Limit::FiveHour))
            .cutting_short(true)
            .resetting(Some(start + TimeDelta::minutes(90))),
    );
    let id = session.id;
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(session)),
    ];
    feed(&shell, cx, events);
    open_session(&shell, cx, id);
    assert_eq!(headline(cx), "Your 5-hour limit is used up");

    let told = Rc::new(Cell::new(0));
    let counted = told.clone();
    let cockpit = cockpit(&shell, cx);
    let _hearing = cx.update(|_, cx| {
        cx.subscribe(&cockpit, move |_, change: &Change, _| {
            if *change == Change::Session(id) {
                counted.set(counted.get() + 1);
            }
        })
    });
    cx.executor().advance_clock(Duration::from_secs(120));
    frame(cx);
    assert_eq!(told.get(), 0, "it is not over yet");

    time::hold(start + TimeDelta::minutes(480));
    cx.executor().advance_clock(Duration::from_secs(61));
    frame(cx);
    assert_eq!(told.get(), 1);
    assert_eq!(headline(cx), "Your limit has reset");
}
