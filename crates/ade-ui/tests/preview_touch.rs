#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use ade_core::{EventBus, Surface};
use ade_mcp::Toolbox;
use ade_ui::cockpit::PanelTab;
use ade_ui::ids;
use ade_ui::toasts;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Modifiers, TestAppContext, VisualTestContext};
use serde_json::json;

use support::device::{Notes, TwoPhones};
use support::{cockpit, feed, frame, open_on, open_session, wait_until, world};

fn call(toolbox: &Toolbox, session: ade_core::SessionId, tool: &str, arguments: serde_json::Value) {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let reply = runtime.block_on(toolbox.call(session, tool, arguments));
    assert!(!reply.failed, "{}", reply.text);
}

#[gpui_kit::test]
fn each_phone_shows_on_its_own_tab_and_a_click_reaches_it(cx: &mut TestAppContext) {
    let home = tempfile::tempdir().unwrap();
    let bus = EventBus::new(256);
    let (shell, cx) = open_on(cx, &bus);
    cx.executor().allow_parking();
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    let notes = Notes::default();
    notes.show_a_phone_screen();
    let machine = Arc::new(TwoPhones {
        notes: notes.clone(),
    });
    let toolbox = Toolbox::on(bus.clone(), home.path(), machine);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| {
        cockpit.use_tools(toolbox.clone(), None, cx);
        cockpit.show_panel(PanelTab::Preview, cx);
    });
    for device in ["ios:sim-1", "android:emu-1"] {
        call(
            &toolbox,
            running.id,
            "device_start",
            json!({ "device": device }),
        );
    }
    wait_until(cx, "both devices to be known", |cx| {
        cockpit.read_with(cx, |cockpit, _| cockpit.device_surfaces(running.id).len()) == 2
    });

    for surface in [Surface::Android, Surface::IosSim] {
        cockpit.update(cx, |cockpit, cx| cockpit.show_surface(surface, cx));
        wait_until(cx, "the tab's phone", |cx| {
            frame(cx);
            cx.update(|window, _| window.try_find(ids::preview_screen(0)).is_some())
        });
        cx.update(|window, _| {
            assert!(window.try_find(ids::preview_screen(0)).is_some());
            assert!(
                window.try_find(ids::preview_screen(1)).is_none(),
                "{surface:?} shows another platform's phone"
            );
        });
    }

    cockpit.update(cx, |cockpit, cx| cockpit.show_surface(Surface::Android, cx));
    frame(cx);
    let shown = cx.update(|window, _| window.find(ids::preview_screen(0)).bounds());
    cx.simulate_click(shown.center(), Modifiers::default());
    wait_until(cx, "the click to reach the emulator", |_| {
        !notes.starting("tap").is_empty()
    });
    let tap = notes.starting("tap").remove(0);
    let at = tap.strip_prefix("tap android ").unwrap_or(&tap);
    let (across, down) = at.split_once(',').unwrap();
    for (found, middle, pixel) in [(across, 450, 3), (down, 2000, 8)] {
        let off_the_middle = found.parse::<i32>().unwrap().abs_diff(middle);
        assert!(
            off_the_middle < pixel,
            "less than one pixel of the preview: {tap}"
        );
    }

    notes.stop_taking_taps();
    cx.simulate_click(shown.center(), Modifiers::default());
    wait_until(cx, "the lost touch to be said", |cx| {
        !touch_toasts(cx).is_empty()
    });
    assert!(touch_toasts(cx)[0].contains("the device is offline"));
    cx.update(|_, cx| {
        for id in 0..8 {
            toasts::dismiss(id, cx);
        }
    });
    cx.simulate_click(shown.center(), Modifiers::default());
    wait_until(cx, "the third click to reach the emulator", |_| {
        notes.starting("tap").len() == 3
    });
    for _ in 0..5 {
        frame(cx);
    }
    assert!(
        touch_toasts(cx).is_empty(),
        "the same failure is said twice"
    );
}

fn touch_toasts(cx: &mut VisualTestContext) -> Vec<String> {
    cx.update(|_, cx| {
        toasts::shown(cx)
            .iter()
            .map(|toast| toast.message().to_string())
            .filter(|message| message.contains("touch"))
            .collect()
    })
}
