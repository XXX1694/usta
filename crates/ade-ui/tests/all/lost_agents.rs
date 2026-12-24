use std::time::{Duration, Instant};

use ade_bridge::{Falls, Part};
use ade_ui::{ids, toasts};
use gpui_kit::{TestAppContext, VisualTestContext};
use tokio::sync::watch;

use crate::support::settings::click;
use crate::support::stored::{Stand, stand};
use crate::support::{frame, wait_until};

const LOST: &str = "Usta lost the agents for a moment";
const DEAF: &str = "Usta does not hear the agents yet";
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
