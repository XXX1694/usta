use std::sync::Arc;

use ade_core::{BusEvent, EventBus, Scene, TextSize, time};
use ade_ui::cockpit::PanelTab;
use ade_ui::{ids, stage, text_size};
use ade_words::{Tongue, here};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Pixels, TestAppContext, px, size};

use crate::devices::step;
use crate::support::{cockpit, feed, frame, open, open_on, open_session, wait_until, world};

const AROUND_A_PHONE: Pixels = px(8.);

#[gpui_kit::test]
fn the_steps_give_way_to_the_screen_in_every_window_and_size_of_text(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Preview, cx));
    let checked = [
        "the cart",
        "the total",
        "the coupon",
        "the receipt",
        "the way back",
        "the empty cart",
    ];
    let steps = checked.map(|what| step(&running, "check_passed", what, None));
    let ids: Vec<_> = steps.iter().map(|step| step.id).collect();
    let events = steps.map(|step| BusEvent::Trace(Arc::new(step)));
    feed(&shell, cx, events.to_vec());
    let seen = |cx: &mut gpui_kit::VisualTestContext| {
        frame(cx);
        frame(cx);
        cx.update(|window, _| {
            let shown = ids.iter().map(|id| ids::qa_step(*id));
            let shown: Vec<bool> = shown.map(|id| window.try_find(id).is_some()).collect();
            (shown, window.find(ids::QA_CARD).bounds())
        })
    };
    let mut counted = Vec::new();
    for (wide, high) in [(880., 684.), (1000., 700.), (1440., 900.)] {
        for percent in [100, 130] {
            cx.update(|_, cx| text_size::follow(TextSize::nearest(percent), cx));
            cx.simulate_resize(size(px(wide), px(high)));
            let (shown, card) = seen(cx);
            let count = shown.iter().filter(|shown| **shown).count();
            assert!(
                shown.iter().rev().take(count).all(|shown| *shown),
                "the last ones stay: {shown:?}"
            );
            assert!(
                card.top() >= px(440.),
                "{wide}x{high} at {percent}: the steps begin at {card:?}"
            );
            counted.push(count);
        }
    }
    assert_eq!(counted[4], 6, "{counted:?}");
    assert_eq!(counted[1], 0, "one line is left: {counted:?}");
    cx.simulate_resize(size(px(880.), px(684.)));
    frame(cx);
    cx.update(|window, cx| window.click(ids::QA_MORE, cx));
    assert!(seen(cx).0.iter().all(|shown| *shown));
    cx.update(|window, cx| window.click(ids::QA_MORE, cx));
    assert!(!seen(cx).0.iter().any(|shown| *shown));
    cx.update(|_, cx| text_size::follow(TextSize::default(), cx));
}

#[gpui_kit::test]
fn a_phone_keeps_its_height_in_the_smallest_window_with_the_largest_text(cx: &mut TestAppContext) {
    time::hold(Scene::held_at());
    let bus = EventBus::new(1_024);
    let (shell, cx) = open_on(cx, &bus);
    cx.executor().allow_parking();
    cx.update(|_, cx| {
        let toolbox = stage::scene_toolbox();
        stage::set(Scene::Preview, &shell, toolbox, &bus, cx);
    });
    frame(cx);
    let shown = cockpit(&shell, cx).read_with(cx, |cockpit, _| cockpit.shown_session());
    let shown = shown.expect("the scene opens a session");
    let panel = shell.read_with(cx, |shell, _| shell.panel().clone());
    wait_until(cx, "the phone to show its screen", |cx| {
        panel.read_with(cx, |panel, cx| panel.has_frame(shown, cx))
    });
    for tongue in Tongue::ALL {
        let _here = here(tongue);
        for percent in [100, 130] {
            cx.update(|_, cx| text_size::follow(TextSize::nearest(percent), cx));
            cx.simulate_resize(size(px(880.), px(640.)));
            for _ in 0..4 {
                frame(cx);
            }
            let glass = cx.update(|window, _| window.find(ids::preview_screen(0)).bounds());
            let phone = glass.size.height - AROUND_A_PHONE;
            assert!(phone >= px(300.), "{tongue:?} at {percent}: {phone:?}");
        }
    }
    cx.update(|_, cx| text_size::follow(TextSize::default(), cx));
}
