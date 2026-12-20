#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use ade_ui::ids;
use ade_ui::toasts::{self, Toast};
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt;

use support::{frame, open};

#[gpui_kit::test]
fn toasts_stack_in_a_column_of_three_and_close_one_by_one(cx: &mut TestAppContext) {
    let (_shell, cx) = open(cx, None);
    cx.update(|window, cx| {
        for text in ["first", "second", "third", "fourth"] {
            toasts::push(Toast::error(text).sticky(), window, cx);
        }
    });
    frame(cx);
    cx.update(|window, cx| {
        let shown: Vec<String> = toasts::shown(cx)
            .iter()
            .map(|toast| toast.message().to_string())
            .collect();
        assert_eq!(shown, ["fourth", "third", "second"]);
        let cards: Vec<_> = (2..=4).map(|id| window.find(ids::toast(id))).collect();
        let tops: Vec<_> = cards.iter().map(|card| card.bounds().top()).collect();
        assert!(tops.windows(2).all(|pair| pair[0] != pair[1]));
        for pair in cards.windows(2) {
            let (upper, lower) = if pair[0].bounds().top() < pair[1].bounds().top() {
                (&pair[0], &pair[1])
            } else {
                (&pair[1], &pair[0])
            };
            assert!(upper.bounds().bottom() < lower.bounds().top());
        }
        window.click(ids::toast_close(4), cx);
    });
    frame(cx);
    cx.update(|_, cx| {
        let shown: Vec<String> = toasts::shown(cx)
            .iter()
            .map(|toast| toast.message().to_string())
            .collect();
        assert_eq!(shown, ["third", "second", "first"]);
    });
}

#[gpui_kit::test]
fn a_passing_note_goes_away_by_itself_and_a_problem_stays(cx: &mut TestAppContext) {
    let (_shell, cx) = open(cx, None);
    cx.update(|window, cx| {
        toasts::push(Toast::info("saved"), window, cx);
        toasts::push(Toast::error("not saved"), window, cx);
    });
    frame(cx);
    cx.executor().advance_clock(Duration::from_secs(10));
    cx.run_until_parked();
    cx.update(|_, cx| {
        let shown: Vec<String> = toasts::shown(cx)
            .iter()
            .map(|toast| toast.message().to_string())
            .collect();
        assert_eq!(shown, ["not saved"]);
    });
}
