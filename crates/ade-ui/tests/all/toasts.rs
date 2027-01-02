use std::time::Duration;

use ade_ui::toasts::{self, Toast};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

use crate::support::settings::click;
use crate::support::wakeups::live_for;
use crate::support::{cockpit, feed, frame, open, world};

const OPENED: Duration = Duration::from_millis(500);

#[gpui_kit::test]
fn toasts_stack_in_a_column_of_three_and_close_one_by_one(cx: &mut TestAppContext) {
    let (_shell, cx) = open(cx, None);
    cx.update(|window, cx| {
        for text in ["first", "second", "third", "fourth"] {
            toasts::push(Toast::error(text), window, cx);
        }
    });
    live_for(OPENED, cx);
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

fn away_from_home(shell: &Entity<Shell>, cx: &mut VisualTestContext) {
    cockpit(shell, cx).update(cx, |cockpit, cx| cockpit.show_settings(cx));
    frame(cx);
}

#[gpui_kit::test]
fn on_home_a_toast_stands_above_the_command_island(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let (_, _, _, events) = world();
    feed(&shell, cx, events);
    cx.update(|window, cx| toasts::push(Toast::error("not saved"), window, cx));
    live_for(OPENED, cx);
    let (island, toast) = cx.update(|window, _| {
        let island = window.find(ids::HOME_COMMAND).bounds();
        (island, window.find(ids::toast(1)).bounds())
    });
    assert!(toast.bottom() <= island.top(), "{toast:?} over {island:?}");
}

#[gpui_kit::test]
fn a_toast_of_home_stands_beside_the_overview_that_was_called(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(880.), px(684.)));
    let (_, _, _, events) = world();
    feed(&shell, cx, events);
    cockpit(&shell, cx).update(cx, |cockpit, cx| cockpit.toggle_panel(cx));
    cx.update(|window, cx| toasts::push(Toast::error("not saved"), window, cx));
    live_for(OPENED, cx);
    let (over, toast) = cx.update(|window, _| {
        let over = window.find(ids::HOME_OVERVIEW).bounds();
        (over, window.find(ids::toast(1)).bounds())
    });
    assert!(toast.right() <= over.left(), "{toast:?} under {over:?}");
    assert!(toast.left() >= px(0.), "{toast:?}");
}

#[gpui_kit::test]
fn a_toast_never_covers_the_first_words_of_home(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(880.), px(640.)));
    let (_, _, _, events) = world();
    feed(&shell, cx, events);
    cx.update(|window, cx| toasts::push(Toast::error("not saved"), window, cx));
    live_for(OPENED, cx);
    let bounds = |id: &'static str, cx: &mut VisualTestContext| {
        cx.update(|window, _| window.find(id).bounds())
    };
    let (words, toast) = (bounds(ids::HOME_HEADLINE, cx), bounds(ids::TOASTS, cx));
    assert!(toast.top() > words.bottom());
    assert!(toast.bottom() <= px(640.), "it is whole");
}

#[gpui_kit::test]
fn what_stays_glides_into_the_place_of_what_leaves(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    away_from_home(&shell, cx);
    cx.update(|window, cx| {
        for text in ["first", "second"] {
            toasts::push(Toast::error(text), window, cx);
        }
    });
    live_for(OPENED, cx);
    let top = |cx: &mut VisualTestContext| {
        cx.update(|window, _| window.find(ids::toast(1)).bounds().top())
    };
    let (rested, first) = (
        top(cx),
        cx.update(|window, _| window.find(ids::toast(2)).bounds().top()),
    );
    click(ids::toast_close(2), cx);
    assert!(rested - top(cx) < px(8.), "it does not jump");
    live_for(Duration::from_millis(100), cx);
    let on_its_way = top(cx);
    assert!(on_its_way < rested - px(8.) && on_its_way > first + px(4.));
    live_for(OPENED, cx);
    assert!((top(cx) - first).abs() < px(1.));
    cx.update(|window, _| assert!(window.try_find(ids::toast(2)).is_none()));
}

#[gpui_kit::test]
fn with_reduce_motion_a_toast_is_there_and_gone_at_once(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    away_from_home(&shell, cx);
    cx.update(|window, cx| {
        cx.set_reduce_motion(true);
        toasts::push(Toast::error("first"), window, cx);
        toasts::push(Toast::error("second"), window, cx);
    });
    frame(cx);
    frame(cx);
    let tops = cx.update(|window, _| [1, 2].map(|id| window.find(ids::toast(id)).bounds().top()));
    assert!(tops[0] > tops[1] + px(20.));
    click(ids::toast_close(2), cx);
    let moved = cx.update(|window, _| window.find(ids::toast(1)).bounds().top());
    assert!((moved - tops[1]).abs() < px(1.));
}
