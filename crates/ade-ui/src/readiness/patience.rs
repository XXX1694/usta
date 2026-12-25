use std::time::Duration;

use ade_bridge::readiness::Step;
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, TestSupportExt, div};

use crate::ids;
use crate::tokens::{Type, press, space};
use crate::words::Words as _;

pub(super) const LONG_LOOK: Duration = Duration::from_secs(4);
pub(super) const A_SECOND: Duration = Duration::from_secs(1);
const SLOW: Duration = Duration::from_secs(90);
const MINUTE: u64 = 60;

pub(super) fn way_out(
    has_ended: bool,
    is_done: bool,
    looks_for: Option<Duration>,
) -> Option<&'static str> {
    match looks_for {
        _ if is_done => None,
        _ if !has_ended => Some(say::common::cancel()),
        Some(spent) if spent < LONG_LOOK => None,
        _ => Some(say::common::close()),
    }
}

pub(super) fn is_counted(step: Step) -> bool {
    matches!(step, Step::Install | Step::Update)
}

pub(super) fn is_slow(spent: Duration) -> bool {
    spent >= SLOW
}

pub(super) fn counted(spent: Duration) -> String {
    let seconds = spent.as_secs();
    format!("{}:{:02}", seconds / MINUTE, seconds % MINUTE)
}

pub(super) fn slow(copy: Button, cx: &App) -> impl IntoElement + use<> {
    let quiet = cx.theme().muted_foreground;
    let told: Div = div()
        .min_w_0()
        .type_meta()
        .text_color(quiet)
        .child(say::readiness::slow_run_it_yourself());
    h_flex()
        .id(ids::STEP_SLOW)
        .w_full()
        .flex_wrap()
        .justify_between()
        .gap_x(space::S3)
        .child(told)
        .child(
            copy.word(cx.theme().foreground, cx)
                .flex_none()
                .mr(-press::PAD),
        )
        .test_support()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_look_has_no_way_out_and_a_long_one_can_be_closed() {
        let long = LONG_LOOK + Duration::from_secs(1);
        assert_eq!(way_out(false, false, None), Some("Cancel"));
        assert_eq!(way_out(true, false, Some(Duration::ZERO)), None);
        assert_eq!(way_out(true, false, Some(long)), Some("Close"));
        assert_eq!(way_out(true, false, None), Some("Close"));
        assert_eq!(way_out(true, true, None), None);
    }

    #[test]
    fn the_wait_is_counted_in_minutes_and_seconds() {
        let after = |seconds| counted(Duration::from_secs(seconds));
        assert_eq!([after(0), after(42), after(90)], ["0:00", "0:42", "1:30"]);
        assert_eq!(after(605), "10:05");
        assert!(!is_slow(Duration::from_secs(89)) && is_slow(SLOW));
    }
}
